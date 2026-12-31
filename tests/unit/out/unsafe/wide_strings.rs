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
impl std_reverse_iterator_wchar_t_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_);
        let mut position: *mut i32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_wchar_t_ptr_> {
        let this = (this.as_ptr() as *mut std_reverse_iterator_wchar_t_ptr_);
        (*this).base_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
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
impl std_reverse_iterator_char16_t_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut u16) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut u16 {
        let this = (this.as_ptr() as *const std_reverse_iterator_char16_t_ptr_);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u16> {
        let this = (this.as_ptr() as *const std_reverse_iterator_char16_t_ptr_);
        let mut position: *mut u16 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_char16_t_ptr_> {
        let this = (this.as_ptr() as *mut std_reverse_iterator_char16_t_ptr_);
        (*this).base_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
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
impl std_reverse_iterator_char32_t_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut u32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut u32 {
        let this = (this.as_ptr() as *const std_reverse_iterator_char32_t_ptr_);
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<u32> {
        let this = (this.as_ptr() as *const std_reverse_iterator_char32_t_ptr_);
        let mut position: *mut u32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_char32_t_ptr_> {
        let this = (this.as_ptr() as *mut std_reverse_iterator_char32_t_ptr_);
        (*this).base_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
}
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false__ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true__ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false__ { type DifferenceType = isize ; type ValueType = (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Pointer = *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Reference = LvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true__ { type DifferenceType = isize ; type ValueType = (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Pointer = *const (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false__ { type DifferenceType = isize ; type ValueType = (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Pointer = *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Reference = LvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true__ { type DifferenceType = isize ; type ValueType = (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Pointer = *const (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_);
    let b = (b.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_);
    return ((std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind(&raw const (*a))))
        != (std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_char16_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_char16_t_ptr_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_char16_t_ptr_);
    let b = (b.as_ptr() as *const std_reverse_iterator_char16_t_ptr_);
    return ((std_reverse_iterator_char16_t_ptr_::base(LvalueRef::bind(&raw const (*a))))
        != (std_reverse_iterator_char16_t_ptr_::base(LvalueRef::bind(&raw const (*b)))));
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std_reverse_iterator_char32_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_char32_t_ptr_>>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_char32_t_ptr_);
    let b = (b.as_ptr() as *const std_reverse_iterator_char32_t_ptr_);
    return ((std_reverse_iterator_char32_t_ptr_::base(LvalueRef::bind(&raw const (*a))))
        != (std_reverse_iterator_char32_t_ptr_::base(LvalueRef::bind(&raw const (*b)))));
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    __empty: u8,
}
impl std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ );
        let a = (a.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let b = (b.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = a ;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    __empty: u8,
}
impl std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ );
        let a = (a.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let b = (b.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = a ;
            operator_lt_4(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{
    __empty: u8,
}
impl std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ );
        let a = (a.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        let b = (b.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = a ;
            operator_lt_5(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___
{
    __empty: u8,
}
impl std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        b: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ );
        let a = (a.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        let b = (b.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = a ;
            operator_lt_6(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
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
}pub unsafe fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr()
        as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr()
        as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args_1 = (args_1.as_ptr() as *mut std___cpp2rust_mapped);
    let args_2 = (args_2.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_2_1(__p, ( * args_1 ) , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_11 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args: LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *const (
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_12 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_13 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)> >>, args: LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *const (
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_14 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)> >>, args: RvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_15 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)> >>, args: LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *const (
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_16 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)> >>, args: RvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_17 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args: LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_18 ( allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__{
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let args = (args.as_ptr()
        as *mut (
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        ));
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_19(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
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
pub unsafe fn __cpp2rust_delete_20(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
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
pub unsafe fn __cpp2rust_delete_21(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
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
pub unsafe fn __cpp2rust_delete_22(
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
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
pub unsafe fn __cpp2rust_copied_23(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_24(
    __return: *mut CxxAllocator<u16>,
    allocator: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_25(
    __return: *mut CxxAllocator<u32>,
    allocator: LvalueRef<Const<CxxAllocator<u32>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_26(
    __return: *mut CxxAllocator<(
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        i32,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_27(
    __return: *mut CxxAllocator<(
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        i32,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_28(
    __return: *mut CxxAllocator<(
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        i32,
    )>,
    allocator: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_29(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_30(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u16>);
    let b = (b.as_ptr() as *const CxxAllocator<u16>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_31(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u32>);
    let b = (b.as_ptr() as *const CxxAllocator<u32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_32(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_33(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_34(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_35(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_36(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u16>);
    let b = (b.as_ptr() as *const CxxAllocator<u16>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_37(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u32>);
    let b = (b.as_ptr() as *const CxxAllocator<u32>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_38(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_39(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_40(
    a: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
    b: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let b = (b.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_41(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *mut CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_42(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<CxxAllocator<u16>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<u16>);
    let other = (other.as_ptr() as *mut CxxAllocator<u16>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_43(
    allocator: LvalueRef<CxxAllocator<u32>>,
    other: LvalueRef<CxxAllocator<u32>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<u32>);
    let other = (other.as_ptr() as *mut CxxAllocator<u32>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    {}
}
pub unsafe fn __cpp2rust_move_allocator_46(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_47(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<i32>);
    let b = (b.as_ptr() as *const CxxAllocator<i32>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_48(
    a: LvalueRef<Const<CxxAllocator<u16>>>,
    b: LvalueRef<Const<CxxAllocator<u16>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u16>);
    let b = (b.as_ptr() as *const CxxAllocator<u16>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_49(
    a: LvalueRef<Const<CxxAllocator<u32>>>,
    b: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let a = (a.as_ptr() as *const CxxAllocator<u32>);
    let b = (b.as_ptr() as *const CxxAllocator<u32>);
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_50(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<i32>);
    let other = (other.as_ptr() as *const CxxAllocator<i32>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_51(
    allocator: LvalueRef<CxxAllocator<u16>>,
    other: LvalueRef<Const<CxxAllocator<u16>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<u16>);
    let other = (other.as_ptr() as *const CxxAllocator<u16>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_52(
    allocator: LvalueRef<CxxAllocator<u32>>,
    other: LvalueRef<Const<CxxAllocator<u32>>>,
) {
    let allocator = (allocator.as_ptr() as *mut CxxAllocator<u32>);
    let other = (other.as_ptr() as *const CxxAllocator<u32>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_53(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            i32,
        )>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_54(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
            i32,
        )>);
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_55(
    allocator: LvalueRef<
        CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>,
    >,
    other: LvalueRef<
        Const<
            CxxAllocator<(
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
                i32,
            )>,
        >,
    >,
) {
    let allocator = (allocator.as_ptr()
        as *mut CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    let other = (other.as_ptr()
        as *const CxxAllocator<(
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
            i32,
        )>);
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_ { pub unsafe fn key ( value: LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>, ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { let value = (value.as_ptr() as *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_ { pub unsafe fn key ( value: LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>, ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { let value = (value.as_ptr() as *const (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_ { pub unsafe fn key ( value: LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>, ) -> LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >> { let value = (value.as_ptr() as *const (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = ( * this ) . __node_ ; __cpp2rust_delete_22 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = ( * this ) . __node_ ; __cpp2rust_delete_19 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = ( * this ) . __node_ ; __cpp2rust_delete_20 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ , pub __allocator_ : *mut CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_3(RvalueRef::bind(other ))); ;
;
std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); if ! ( ( ( * this ) . __node_ ).is_null() ) { ( { let _allocator: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = ( * this ) . __node_ ; __cpp2rust_delete_21 ( LvalueRef ::bind ( _allocator ) , _object , ) } ) ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>, ) { let args = (args.as_ptr() as *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key )) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        i32,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>, ) { let args = (args.as_ptr() as *const (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key )) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        i32,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>, ) { let args = (args.as_ptr() as *const (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key )) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__
{
    pub __base: std___cpp2rust_tree_link,
    pub value: (
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        i32,
    ),
}
impl Upcast<std___cpp2rust_tree_link> for std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) -> *mut std___cpp2rust_tree_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_link ) } }
impl Downcast<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__> for std___cpp2rust_tree_link { unsafe fn downcast(__p: *mut std___cpp2rust_tree_link ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  { (derived_ptr!(__p, std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_tree_next_56(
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
pub unsafe fn __cpp2rust_tree_previous_57(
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
pub unsafe fn __cpp2rust_tree_replace_58(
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
pub unsafe fn __cpp2rust_tree_rotate_left_59(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_58(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_60(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_58(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_61(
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
                __cpp2rust_tree_rotate_left_59(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_60(header, grandparent);
        } else {
            if ((link) == ((*parent).left)) {
                __cpp2rust_tree_rotate_right_60(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_59(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) ) . value as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Pointer = *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Reference = LvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Pointer = *const (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) { let this = (this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ ); return ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) ) . value as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ ); ( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ ); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_56 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Pointer = *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Reference = LvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ ); (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Pointer = *const (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_62(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_63(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_64(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    allocator_: CxxAllocator<(
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        i32,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_26 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__lower_bound_79_class_std_basic_string_wchar_t_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); __cpp2rust_delete_19 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_0: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = & position ; temporary!(__tmp_0 = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_62 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_0 ) , ) } ) } { 'for_body: { { temporary!(__tmp_1: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_1 = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_57 ( parent , ) ;
} return if std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_61 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); { return { temporary!(__tmp_2: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_2, std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_2 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args = (args.as_ptr() as *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); return __cpp2rust_new_node_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_:
        std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___,
    allocator_: CxxAllocator<(
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        i32,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_27 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__lower_bound_79_class_std_basic_string_char16_t_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); __cpp2rust_delete_20 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_33 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_3: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = & position ; temporary!(__tmp_3 = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_63 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_3 ) , ) } ) } { 'for_body: { { temporary!(__tmp_4: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_4 = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char16_t___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_57 ( parent , ) ;
} return if std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_61 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); { return { temporary!(__tmp_5: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_5, std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_5 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char16_t___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char16_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let args = (args.as_ptr() as *const (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ); return __cpp2rust_new_node_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char16_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ); return __cpp2rust_new_node_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char16_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_54 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_:
        std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___,
    allocator_: CxxAllocator<(
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        i32,
    )>,
}
impl std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); (&raw mut (*this).header_).write((Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_28 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ = (Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link ) ;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_58 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__lower_bound_79_class_std_basic_string_char32_t_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); __cpp2rust_delete_21 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_6: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = & position ; temporary!(__tmp_6 = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_64 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_6 ) , ) } ) } { 'for_body: { { temporary!(__tmp_7: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = ZeroInitialization::zero_init());( { let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_7 = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_struct_std_pair_const_class_std_basic_string_char32_t___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__insert_hint ( LvalueRef::bind(this ) , _hint , _node , ) } ) } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if ( ( parent ) == ( ( * ( * this ) . header_ ) . left ) ) { return parent ;
} previous = __cpp2rust_tree_previous_57 ( parent , ) ;
} return if std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let mut left : bool = ( ( ( parent ) == ( ( * this ) . header_ ) ) ) || ( std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , ) ) ;
;
;
__cpp2rust_tree_insert_61 ( ( * this ) . header_ , parent , left , (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_tree_link ) ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::lower_bound_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ((position ), (false )) ) ;
return ;
;
} __return .write ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__attach ( LvalueRef::bind(this ) , parent , node , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); { return { temporary!(__tmp_8: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_, bool) = ZeroInitialization::zero_init());((*temporary!(__tmp_8, std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_8 , node , ) ) ) ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link = (base_ptr!(std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_const_struct_std_pair_const_class_std_basic_string_char32_t___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link ) ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); if ( ( ( * other ) . size_ ) == ( 0_usize ) ) { ;
return ;
;
} ( * ( * this ) . header_ ) . parent = ( { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) } ) ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char32_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_75_const_struct_std_pair_const_class_std_basic_string_char32_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let args = (args.as_ptr() as *const (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ); return __cpp2rust_new_node_15 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_75_struct_std_pair_const_class_std_basic_string_char32_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ); return __cpp2rust_new_node_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_79_class_std_basic_string_char32_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >>, ) -> *mut std___cpp2rust_tree_link { let this = (this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); ( { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) } ) ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
( * this ) . compare_ = ( * other ) . compare_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_55 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_40 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_46 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} ( * this ) . compare_ = ( * other ) . compare_ ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_wchar_t___int__value_compare {
    compare_: std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
}
impl std_map_std_basic_string_wchar_t___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub __base : std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_> for std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ) -> *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ) } }
impl Downcast<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___> for std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ) -> *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___  { (derived_ptr!(__p, std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___, __base) as *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ) } }
impl std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); return LvalueRef ::bind ( { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_9, std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_9 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::__try_emplace_12_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_wchar_t_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_10: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = ( { temporary!(__tmp_10 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_10 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char16_t___int__value_compare {
    compare_:
        std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___,
}
impl std_map_std_basic_string_char16_t___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub __base : std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_> for std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ) } }
impl Downcast<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___> for std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_ ) -> *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___  { (derived_ptr!(__p, std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___, __base) as *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ) } }
impl std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); return LvalueRef ::bind ( { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_11, std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_11 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_, bool) , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::__try_emplace_12_class_std_basic_string_char16_t_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char16_t_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_, bool) , key: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_12: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__  = ( { temporary!(__tmp_12 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char16_t_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_12 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char32_t___int__value_compare {
    compare_:
        std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t___,
}
impl std_map_std_basic_string_char32_t___int__value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub __base : std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ , }
impl Upcast<std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_> for std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { unsafe fn upcast(__p: *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ) -> *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ) } }
impl Downcast<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___> for std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_ ) -> *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___  { (derived_ptr!(__p, std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___, __base) as *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ) } }
impl std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_4 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); return LvalueRef ::bind ( { temporary!(__tmp_13: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_, bool) = ZeroInitialization::zero_init());& mut (( * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_arrow ( LvalueRef::bind(& ((*temporary!(__tmp_13, std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::try_emplace_9 ( LvalueRef::bind(this ) , &raw mut __tmp_13 , RvalueRef ::bind ( key ) , ) ) ) ).0 ) , ) ) ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_9 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_, bool) , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::__try_emplace_12_class_std_basic_string_char32_t_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_12_class_std_basic_string_char32_t_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_, bool) , key: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ >, ) { let this = (this.as_ptr() as *mut std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ); let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ((std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::lower_bound_58 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ), (false )) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());((( { let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__  = ( { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__new_75_struct_std___cpp2rust_mapped_class_std_basic_string_char32_t_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , RvalueRef ::bind ( key ) , ) } ) ; std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , parent , _node , ) } ) ), (true )) } ) ;
return ;
;
} }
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
pub struct std_hash_std_basic_string_char__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    __empty: u8,
}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ );
        let chars = (chars.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let self_ : *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = chars ;
        return {
            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash((&(*temporary!(__tmp_15 = std::slice::from_raw_parts((( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as *const libc::c_char ) ), (( ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<i32>() as u64 ) ) as usize ) )).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() ) ) ))
        };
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
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        mut first: std_reverse_iterator_wchar_t_ptr_,
        mut last: std_reverse_iterator_wchar_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_class_std_reverse_iterator_wchar_t_ptr__void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_68: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_add_69(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    ({
        let _a: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(&raw const (*a)),
            );
        let _a_n: usize = (*a).size_;
        let _b: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(&raw const (*b)),
            );
        let _b_n: usize = (*b).size_;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_70(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut a: *const i32,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let b = (b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    ({
        let _a: *const i32 = a;
        let _a_n: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length(
                a,
            );
        let _b: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(&raw const (*b)),
            );
        let _b_n: usize = (*b).size_;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_71(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut b: i32,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    ({
        let _a: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(&raw const (*a)),
            );
        let _a_n: usize = (*a).size_;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__concat(
            __return,
            _a,
            _a_n,
            (&mut b as *mut i32).cast_const(),
            1_usize,
        )
    });
    return;
}
pub unsafe fn operator_add_72(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    a: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut b: *const i32,
) {
    let a = (a.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(__return, RvalueRef::bind(((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind(&raw mut ( * a ) ) , b , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) )) ;
    return;
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    return ( ( ( ( * a ) . size_ ) == ( ( * b ) . size_ ) ) ) && ( ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 ) ) ) ;
}
pub unsafe fn operator_ne_73(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut b: *const i32,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    return ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_148 ( LvalueRef::bind(&raw const ( * a ) ) , b , ) ) != ( 0 ) ) ;
}
pub unsafe fn operator_lt_4(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    return ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) < ( 0 ) ) ;
}
pub unsafe fn swap_74(
    a: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    b: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let a = (a.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    let b = (b.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::swap(
        LvalueRef::bind(&raw mut (*a)),
        LvalueRef::bind(b),
    );
}
pub type anon_75 = usize;
pub const anon_75___local: anon_75 = 3;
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            temporary!(__tmp_16: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_16, __cpp2rust_copied_23 ( &raw mut __tmp_16 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        list: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        ({
            let _chars: *const i32 = (*list).begin();
            let _n: usize = (*list).size();
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_75 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn operator_assign_20(
        this: LvalueRef<Self>,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_77 ( LvalueRef::bind(this ) , 1_usize , c , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn operator_assign_21(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            temporary!(__tmp_17: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            return LvalueRef ::bind ( ((( { temporary!(__tmp_17 = ( * list ) .clone() ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_79 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_17) , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) );
        };
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return {
            let mut __v: std_reverse_iterator_wchar_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_wchar_t_ptr_::constructor_2(
                &raw mut __v,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(this),
                ),
            );
            __v
        };
    }
    pub unsafe fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return {
            let mut __v: std_reverse_iterator_wchar_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_wchar_t_ptr_::constructor_2(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if (((*this).capacity_) > (anon_75___local as usize)) {
            (*this).capacity_
        } else {
            (anon_75___local as usize)
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > ((*this).size_)) {
            ({
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            });
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_i32,
        );
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > ((*this).capacity_)) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((pos) >= ((*this).size_)) {
            throwing___throw_out_of_range_76(c"basic_string::at".as_ptr());
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            });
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
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = chars ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef::bind(if (((this).cast_const()) == (other)) {
            (&mut (*this)
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__)
        } else {
            ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) )
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((this) != (other)) {
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_35(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut i32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this ) , ) ;
                ({
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_41(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                ({
                    let _chars: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , )
                });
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _n: usize  = ( * this ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn assign_75(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = chars ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn assign_77(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
            LvalueRef::bind(this),
        );
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this ) , n , c , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn assign_79(
        this: LvalueRef<Self>,
        list: ParameterObject<CxxInitializerList<i32>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = (( * list ) ).begin() ; let _n: usize  = (( * list ) ).size() ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind(&raw const (*other)),
            other_pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) . offset ( ( other_pos ) as isize ) ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(&raw const ( * other ) ) , other_pos , n , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef::bind({
            temporary!(__tmp_19: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_18: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            ((( { temporary!(__tmp_18, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(&raw mut __tmp_18, n , c , LvalueRef::bind(temporary!(__tmp_19 = CxxAllocator::zero_init() ) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(this ) , pos , LvalueRef ::bind ( & mut __tmp_18 ) , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ )
        });
    }
    pub unsafe fn insert_88(
        this: LvalueRef<Self>,
        mut position: *const i32,
        mut n: usize,
        mut c: i32,
    ) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut pos : usize = ( ( ( ( position as usize ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
            LvalueRef::bind(this),
            pos,
            n,
            c,
        );
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        if ((n) != (0_usize)) {
            ({
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn erase_95(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut pos : usize = ( ( ( ( first as usize ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93(
            LvalueRef::bind(this),
            pos,
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed()) as i64) as usize),
        );
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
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
        ({
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = chars ; let _chars_n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , pos , n , _chars , _chars_n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(old, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(RvalueRef::bind(other )));
        assign!((*other) = RvalueRef((*this)));
        assign!((*this) = RvalueRef(old));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const i32)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > ((*this).size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if ((pos) < (((*this).size_).wrapping_sub(n))) {
            pos
        } else {
            ((*this).size_).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
                if ((pos) == (0_usize)) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_123(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_116(
                LvalueRef::bind(this),
                _chars,
                pos,
                _n,
            )
        });
    }
    pub unsafe fn find_124(this: LvalueRef<Const<Self>>, mut c: i32, mut pos: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_116 ( LvalueRef::bind(this ) , ( ( & mut c as *mut i32 ) ) .cast_const() , pos , 1_usize , ) ;
    }
    pub unsafe fn rfind_126(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rfind_117(
                LvalueRef::bind(this),
                _chars,
                pos,
                _n,
            )
        });
    }
    pub unsafe fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_of_118 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_not_of_119 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_of_120 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_not_of_121 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::substr".as_ptr(),
        );
        {
            temporary!(__tmp_20: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) , LvalueRef::bind(temporary!(__tmp_20 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, _b, _b_n,
            )
        });
    }
    pub unsafe fn compare_148(this: LvalueRef<Const<Self>>, mut chars: *const i32) -> i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const i32 = chars;
            let _b_n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, _b, _b_n,
            )
        });
    }
    pub unsafe fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::compare".as_ptr(),
        );
        return ({
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
            let _a_n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, chars, chars_n,
            )
        });
    }
    pub unsafe fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
    ) -> i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ({
            let _chars: *const i32 = chars;
            let _chars_n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_149(
                LvalueRef::bind(this),
                pos,
                n,
                _chars,
                _chars_n,
            )
        });
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_21: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_21 = 0_i32);
                char_traits_eq_77(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_21),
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
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __compare(
        mut a: *const i32,
        mut a_n: usize,
        mut b: *const i32,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if ({
                        let _a: *const i32 = &(*a.offset((i) as isize));
                        let _b: *const i32 = &(*b.offset((i) as isize));
                        char_traits_lt_78(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const i32 = &(*b.offset((i) as isize));
                        let _b: *const i32 = &(*a.offset((i) as isize));
                        char_traits_lt_78(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __concat(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut a: *const i32,
        mut a_n: usize,
        mut b: *const i32,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::reserve_44(
            LvalueRef::bind(&raw mut string),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(&raw mut string),
            a,
            a_n,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(&raw mut string),
            b,
            b_n,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(&mut string),
        );
        return;
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut i32)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_76(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ({
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_29(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind(&raw mut (*other)),
            );
        } else {
            ({
                let _chars: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
            });
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ( ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { throwing___throw_length_error_79 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_75___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> bool {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if !({
                        let _a: *const i32 =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const i32 = &(*chars.offset((i) as isize));
                        char_traits_eq_77(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    unsafe fn __has(mut chars: *const i32, mut n: usize, mut c: i32) -> bool {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if char_traits_eq_77(
                        LvalueRef::bind(&(*chars.offset((i) as isize))),
                        LvalueRef::bind(&c),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    unsafe fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if ( ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( pos ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: *const i32,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        {
            let mut i: usize = if ((pos) < ((*this).size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                (*this).size_
            };
            'loop_: while ((i) > (0_usize)) {
                'for_body: {
                    if ( ( ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( ( i ) . wrapping_sub ( 1_usize ) ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return ( i ) . wrapping_sub ( 1_usize ) ;
}
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((first) != (last)) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( ( * first ) as i32 ) , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_61_class_std_reverse_iterator_wchar_t_ptr__void(
        this: LvalueRef<Self>,
        mut first: std_reverse_iterator_wchar_t_ptr_,
        mut last: std_reverse_iterator_wchar_t_ptr_,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ({
            let _a: *const std_reverse_iterator_wchar_t_ptr_ = &first;
            operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( * ((std_reverse_iterator_wchar_t_ptr_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut i32 ) ) , ) ;
            }
            std_reverse_iterator_wchar_t_ptr_::operator_inc_8(LvalueRef::bind(&raw mut first));
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_47(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut i32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_50(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_73 ( LvalueRef::bind(this ) , RvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: std_reverse_iterator_char16_t_ptr_,
        mut last: std_reverse_iterator_char16_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_61_class_std_reverse_iterator_char16_t_ptr__void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_80: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_add_81(
    __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    ({
        let _a: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _a_n: usize = (*a).size_;
        let _b: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        let _b_n: usize = (*b).size_;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_82(
    __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    mut a: *const u16,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let b = (b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    ({
        let _a: *const u16 = a;
        let _a_n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( a , ) ;
        let _b: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        let _b_n: usize = (*b).size_;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_83(
    __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    mut b: u16,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    ({
        let _a: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _a_n: usize = (*a).size_;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__concat(
            __return,
            _a,
            _a_n,
            (&mut b as *mut u16).cast_const(),
            1_usize,
        )
    });
    return;
}
pub unsafe fn operator_add_84(
    __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    a: RvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    mut b: *const u16,
) {
    let a = (a.as_ptr()
        as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return, RvalueRef::bind(((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_57 ( LvalueRef::bind(&raw mut ( * a ) ) , b , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) )) ;
    return;
}
pub unsafe fn operator_eq_85(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    return ( ( ( ( * a ) . size_ ) == ( ( * b ) . size_ ) ) ) && ( ( ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 ) ) ) ;
}
pub unsafe fn operator_ne_86(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    mut b: *const u16,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    return ( ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_148 ( LvalueRef::bind(&raw const ( * a ) ) , b , ) ) != ( 0 ) ) ;
}
pub unsafe fn operator_lt_5(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    return ( ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) < ( 0 ) ) ;
}
pub type anon_87 = usize;
pub const anon_87___local: anon_87 = 7;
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) {
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        {
            temporary!(__tmp_22: CxxAllocator<u16> = ZeroInitialization::zero_init());
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_22, __cpp2rust_copied_24 ( &raw mut __tmp_22 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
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
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const u16,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: u16,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u16>);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: *const u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_75 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_char16_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return {
            let mut __v: std_reverse_iterator_char16_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_char16_t_ptr_::constructor_2(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_char16_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return {
            let mut __v: std_reverse_iterator_char16_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_char16_t_ptr_::constructor_2(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u16>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return if (((*this).capacity_) > (anon_87___local as usize)) {
            (*this).capacity_
        } else {
            (anon_87___local as usize)
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: u16) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((n) > ((*this).size_)) {
            ({
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            });
        } else {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_u16,
        );
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((n) > ((*this).capacity_)) {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<u16> {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((pos) >= ((*this).size_)) {
            throwing___throw_out_of_range_76(c"basic_string::at".as_ptr());
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u16 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this ) , _n , )
            });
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
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = chars ; let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: *const u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_57 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return LvalueRef::bind(if (((this).cast_const()) == (other)) {
            ( & mut ( * this ) as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ )
        } else {
            ( ((( { let _chars: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) )
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ((this) != (other)) {
            if ({
                let _a: *const CxxAllocator<u16> = &(*this).allocator_;
                let _b: *const CxxAllocator<u16> = &(*other).allocator_;
                __cpp2rust_takes_memory_36(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut u16 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this ) , ) ;
                ({
                    let _allocator: *mut CxxAllocator<u16> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<u16> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_42(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                ({
                    let _chars: *const u16  = ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , )
                });
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((( { let _n: usize  = ( * this ) . size_ ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn assign_75(
        this: LvalueRef<Self>,
        mut chars: *const u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = chars ; let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind(&raw const (*other)),
            other_pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) . offset ( ( other_pos ) as isize ) ; let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind(&raw const ( * other ) ) , other_pos , n , ) ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef::bind({
            temporary!(__tmp_24: CxxAllocator<u16> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
            ((( { temporary!(__tmp_23, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_11(&raw mut __tmp_23, n , c , LvalueRef::bind(temporary!(__tmp_24 = CxxAllocator::zero_init() ) )) ); std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_84 ( LvalueRef::bind(this ) , pos , LvalueRef ::bind ( & mut __tmp_23 ) , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ )
        });
    }
    pub unsafe fn insert_88(
        this: LvalueRef<Self>,
        mut position: *const u16,
        mut n: usize,
        mut c: u16,
    ) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let mut pos : usize = ( ( ( ( position as usize ) . wrapping_sub ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<u16>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_86(
            LvalueRef::bind(this),
            pos,
            n,
            c,
        );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((n) != (0_usize)) {
            ({
                let _to: *mut u16 = (*this).data_.offset((pos) as isize);
                let _from: *const u16 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( _to , _from , _n , )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn erase_95(
        this: LvalueRef<Self>,
        mut first: *const u16,
        mut last: *const u16,
    ) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let mut pos : usize = ( ( ( ( first as usize ) . wrapping_sub ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<u16>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93(
            LvalueRef::bind(this),
            pos,
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<u16>().cast_signed()) as i64) as usize),
        );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u16,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( replaced , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this ) , ) ) .cast_const() , pos , ) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        ({
            let _to: *mut u16 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const u16  = ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                _to, _from, _n,
            )
        });
        ({
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u16  = chars ; let _chars_n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ; std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_96 ( LvalueRef::bind(this ) , pos , n , _chars , _chars_n , ) } ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        object!(old, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(RvalueRef::bind(other )));
        assign!((*other) = RvalueRef((*this)));
        assign!((*this) = RvalueRef(old));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const u16)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        if ((n) > ((*this).size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if ((pos) < (((*this).size_).wrapping_sub(n))) {
            pos
        } else {
            ((*this).size_).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
                if ((pos) == (0_usize)) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_123(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_116(
                LvalueRef::bind(this),
                _chars,
                pos,
                _n,
            )
        });
    }
    pub unsafe fn find_124(this: LvalueRef<Const<Self>>, mut c: u16, mut pos: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_116 ( LvalueRef::bind(this ) , ( ( & mut c as *mut u16 ) ) .cast_const() , pos , 1_usize , ) ;
    }
    pub unsafe fn rfind_126(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rfind_117 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_of_118 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_not_of_119 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_of_120 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_not_of_121 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::substr".as_ptr(),
        );
        {
            temporary!(__tmp_25: CxxAllocator<u16> = ZeroInitialization::zero_init());
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(__return, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) , std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) , LvalueRef::bind(temporary!(__tmp_25 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _a: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( _a , _a_n , _b , _b_n , )
        });
    }
    pub unsafe fn compare_148(this: LvalueRef<Const<Self>>, mut chars: *const u16) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _a: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const u16 = chars;
            let _b_n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( _a , _a_n , _b , _b_n , )
        });
    }
    pub unsafe fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u16,
        mut chars_n: usize,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::compare".as_ptr(),
        );
        return ({
            let _a: *const u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
            let _a_n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__compare ( _a , _a_n , chars , chars_n , )
        });
    }
    pub unsafe fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u16,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return ({
            let _chars: *const u16 = chars;
            let _chars_n: usize  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( chars , ) ;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_149 ( LvalueRef::bind(this ) , pos , n , _chars , _chars_n , )
        });
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_26: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_26 = 0_u16);
                char_traits_eq_88(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_26),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut u16, mut from: *const u16, mut n: usize) {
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
        mut a: *const u16,
        mut a_n: usize,
        mut b: *const u16,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if ({
                        let _a: *const u16 = &(*a.offset((i) as isize));
                        let _b: *const u16 = &(*b.offset((i) as isize));
                        char_traits_lt_89(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const u16 = &(*b.offset((i) as isize));
                        let _b: *const u16 = &(*a.offset((i) as isize));
                        char_traits_lt_89(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __concat(
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        mut a: *const u16,
        mut a_n: usize,
        mut b: *const u16,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::reserve_44(
            LvalueRef::bind(&raw mut string),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(&raw mut string),
            a,
            a_n,
        );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(&raw mut string),
            b,
            b_n,
        );
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return, RvalueRef::bind(& mut string )) ;
        return;
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut u16)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_76(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u16;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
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
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        if ({
            let _a: *const CxxAllocator<u16> = &(*this).allocator_;
            let _b: *const CxxAllocator<u16> = &(*other).allocator_;
            __cpp2rust_same_allocator_30(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        } else {
            ({
                let _chars: *const u16  = ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
            });
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        if ( ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { throwing___throw_length_error_79 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ( ( ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) ) ) ) && ( ( ( n ) > ( ( anon_87___local as usize ) ) ) ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let mut capacity : usize = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        ({
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut u16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let mut moved : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        ({
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const u16,
        mut n: usize,
    ) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if !({
                        let _a: *const u16 =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const u16 = &(*chars.offset((i) as isize));
                        char_traits_eq_88(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    unsafe fn __has(mut chars: *const u16, mut n: usize, mut c: u16) -> bool {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if char_traits_eq_88(
                        LvalueRef::bind(&(*chars.offset((i) as isize))),
                        LvalueRef::bind(&c),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    unsafe fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if ( ( ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( pos ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u16,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        {
            let mut i: usize = if ((pos) < ((*this).size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                (*this).size_
            };
            'loop_: while ((i) > (0_usize)) {
                'for_body: {
                    if ( ( ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( ( i ) . wrapping_sub ( 1_usize ) ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return ( i ) . wrapping_sub ( 1_usize ) ;
}
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn append_61_class_std_reverse_iterator_char16_t_ptr__void(
        this: LvalueRef<Self>,
        mut first: std_reverse_iterator_char16_t_ptr_,
        mut last: std_reverse_iterator_char16_t_ptr_,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        object!(chars, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
        'loop_: while ({
            let _a: *const std_reverse_iterator_char16_t_ptr_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            'for_body: {
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( * ((std_reverse_iterator_char16_t_ptr_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut u16 ) ) , ) ;
            }
            std_reverse_iterator_char16_t_ptr_::operator_inc_8(LvalueRef::bind(&raw mut first));
        }
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        ({
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ );
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<u16> = &(*this).allocator_;
                let _b: *const CxxAllocator<u16> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_48(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut u16 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<u16> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<u16> = &(*other).allocator_;
                __cpp2rust_copy_allocator_51(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_72 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
        return LvalueRef ::bind ( ((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::assign_73 ( LvalueRef::bind(this ) , RvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ) ) ;
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: std_reverse_iterator_char32_t_ptr_,
        mut last: std_reverse_iterator_char32_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_class_std_reverse_iterator_char32_t_ptr__void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_90: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
pub unsafe fn operator_add_91(
    __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    ({
        let _a: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _a_n: usize = (*a).size_;
        let _b: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        let _b_n: usize = (*b).size_;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_92(
    __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    mut a: *const u32,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let b = (b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    ({
        let _a: *const u32 = a;
        let _a_n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( a , ) ;
        let _b: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * b ) ) , ) ;
        let _b_n: usize = (*b).size_;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    });
    return;
}
pub unsafe fn operator_add_93(
    __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    mut b: u32,
) {
    let a = (a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    ({
        let _a: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * a ) ) , ) ;
        let _a_n: usize = (*a).size_;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__concat(
            __return,
            _a,
            _a_n,
            (&mut b as *mut u32).cast_const(),
            1_usize,
        )
    });
    return;
}
pub unsafe fn operator_add_94(
    __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    a: RvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    mut b: *const u32,
) {
    let a = (a.as_ptr()
        as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return, RvalueRef::bind(((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind(&raw mut ( * a ) ) , b , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) )) ;
    return;
}
pub unsafe fn operator_eq_95(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    return ( ( ( ( * a ) . size_ ) == ( ( * b ) . size_ ) ) ) && ( ( ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 ) ) ) ;
}
pub unsafe fn operator_ne_96(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    mut b: *const u32,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    return ( ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_148 ( LvalueRef::bind(&raw const ( * a ) ) , b , ) ) != ( 0 ) ) ;
}
pub unsafe fn operator_lt_6(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> bool {
    let a = (a.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    let b = (b.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    return ( ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) < ( 0 ) ) ;
}
pub type anon_97 = usize;
pub const anon_97___local: anon_97 = 3;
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) {
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        {
            temporary!(__tmp_27: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_27, __cpp2rust_copied_25 ( &raw mut __tmp_27 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let other = (other.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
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
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
        });
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: u32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = (allocator.as_ptr() as *const CxxAllocator<u32>);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_75 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_char32_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return {
            let mut __v: std_reverse_iterator_char32_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_char32_t_ptr_::constructor_2(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn rend_30(this: LvalueRef<Self>) -> std_reverse_iterator_char32_t_ptr_ {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return {
            let mut __v: std_reverse_iterator_char32_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_char32_t_ptr_::constructor_2(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return if (((*this).capacity_) > (anon_97___local as usize)) {
            (*this).capacity_
        } else {
            (anon_97___local as usize)
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: u32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((n) > ((*this).size_)) {
            ({
                let _n: usize = (n).wrapping_sub((*this).size_);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60 ( LvalueRef::bind(this ) , _n , c , )
            });
        } else {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_41(
            LvalueRef::bind(this),
            n,
            0_u32,
        );
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((n) > ((*this).capacity_)) {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn at_50(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<u32> {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((pos) >= ((*this).size_)) {
            throwing___throw_out_of_range_76(c"basic_string::at".as_ptr());
        }
        return LvalueRef::bind(&mut (*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u32 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this ) , _n , )
            });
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
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = chars ; let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn assign_72(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return LvalueRef::bind(if (((this).cast_const()) == (other)) {
            ( & mut ( * this ) as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ )
        } else {
            ( ((( { let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) )
        });
    }
    pub unsafe fn assign_73(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ((this) != (other)) {
            if ({
                let _a: *const CxxAllocator<u32> = &(*this).allocator_;
                let _b: *const CxxAllocator<u32> = &(*other).allocator_;
                __cpp2rust_takes_memory_37(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut u32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind(this ) , ) ;
                ({
                    let _allocator: *mut CxxAllocator<u32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<u32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_43(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                });
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
            } else {
                ({
                    let _chars: *const u32  = ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                    let _n: usize = (*other).size_;
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , )
                });
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((( { let _n: usize  = ( * this ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn assign_75(
        this: LvalueRef<Self>,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = chars ; let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_74 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn insert_85(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut other_pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind(&raw const (*other)),
            other_pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) . offset ( ( other_pos ) as isize ) ; let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind(&raw const ( * other ) ) , other_pos , n , ) ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_82 ( LvalueRef::bind(this ) , pos , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef::bind({
            temporary!(__tmp_29: CxxAllocator<u32> = ZeroInitialization::zero_init());
            temporary!(__tmp_28: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
            ((( { temporary!(__tmp_28, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_11(&raw mut __tmp_28, n , c , LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init() ) )) ); std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_84 ( LvalueRef::bind(this ) , pos , LvalueRef ::bind ( & mut __tmp_28 ) , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ )
        });
    }
    pub unsafe fn insert_88(
        this: LvalueRef<Self>,
        mut position: *const u32,
        mut n: usize,
        mut c: u32,
    ) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let mut pos : usize = ( ( ( ( position as usize ) . wrapping_sub ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<u32>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_86(
            LvalueRef::bind(this),
            pos,
            n,
            c,
        );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((n) != (0_usize)) {
            ({
                let _to: *mut u32 = (*this).data_.offset((pos) as isize);
                let _from: *const u32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( _to , _from , _n , )
            });
            ({
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn erase_95(
        this: LvalueRef<Self>,
        mut first: *const u32,
        mut last: *const u32,
    ) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let mut pos : usize = ( ( ( ( first as usize ) . wrapping_sub ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<u32>() .cast_signed() ) as i64 ) as usize ) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93(
            LvalueRef::bind(this),
            pos,
            ((((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<u32>().cast_signed()) as i64) as usize),
        );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if ((chars_n) == (0_usize)) {
            return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93 ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if ((size) > ((*this).capacity_)) {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( replaced , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(this ) , ) ) .cast_const() , pos , ) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        ({
            let _to: *mut u32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const u32  = ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                _to, _from, _n,
            )
        });
        ({
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const u32  = chars ; let _chars_n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_96 ( LvalueRef::bind(this ) , pos , n , _chars , _chars_n , ) } ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        object!(old, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(RvalueRef::bind(other )));
        assign!((*other) = RvalueRef((*this)));
        assign!((*this) = RvalueRef(old));
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const u32)
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__data ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn rfind_117(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        if ((n) > ((*this).size_)) {
            return (18446744073709551615 as usize);
        }
        pos = if ((pos) < (((*this).size_).wrapping_sub(n))) {
            pos
        } else {
            ((*this).size_).wrapping_sub(n)
        };
        'loop_: while true {
            'for_body: {
                if std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this ) , pos , chars , n , ) { return pos ;
}
                if ((pos) == (0_usize)) {
                    return (18446744073709551615 as usize);
                }
            }
            pos.prefix_dec();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn find_first_of_118(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_first_not_of_119(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_first ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_last_of_120(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , true , ) ;
    }
    pub unsafe fn find_last_not_of_121(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__find_last ( LvalueRef::bind(this ) , chars , pos , n , false , ) ;
    }
    pub unsafe fn find_123(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116(
                LvalueRef::bind(this),
                _chars,
                pos,
                _n,
            )
        });
    }
    pub unsafe fn find_124(this: LvalueRef<Const<Self>>, mut c: u32, mut pos: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116 ( LvalueRef::bind(this ) , ( ( & mut c as *mut u32 ) ) .cast_const() , pos , 1_usize , ) ;
    }
    pub unsafe fn rfind_126(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rfind_117 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_first_of_129(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_of_118 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_first_not_of_132(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_not_of_119 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_of_135(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_of_120 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn find_last_not_of_138(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_not_of_121 ( LvalueRef::bind(this ) , _chars , pos , _n , )
        });
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::substr".as_ptr(),
        );
        {
            temporary!(__tmp_30: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_9(__return, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) , std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) , LvalueRef::bind(temporary!(__tmp_30 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _a: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( _a , _a_n , _b , _b_n , )
        });
    }
    pub unsafe fn compare_148(this: LvalueRef<Const<Self>>, mut chars: *const u32) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _a: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const u32 = chars;
            let _b_n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( _a , _a_n , _b , _b_n , )
        });
    }
    pub unsafe fn compare_149(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u32,
        mut chars_n: usize,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::compare".as_ptr(),
        );
        return ({
            let _a: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
            let _a_n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__compare ( _a , _a_n , chars , chars_n , )
        });
    }
    pub unsafe fn compare_150(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const u32,
    ) -> i32 {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return ({
            let _chars: *const u32 = chars;
            let _chars_n: usize  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( chars , ) ;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_149 ( LvalueRef::bind(this ) , pos , n , _chars , _chars_n , )
        });
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_31: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_31 = 0_u32);
                char_traits_eq_98(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_31),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut u32, mut from: *const u32, mut n: usize) {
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
        mut a: *const u32,
        mut a_n: usize,
        mut b: *const u32,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if ({
                        let _a: *const u32 = &(*a.offset((i) as isize));
                        let _b: *const u32 = &(*b.offset((i) as isize));
                        char_traits_lt_99(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return -1_i32;
                    }
                    if ({
                        let _a: *const u32 = &(*b.offset((i) as isize));
                        let _b: *const u32 = &(*a.offset((i) as isize));
                        char_traits_lt_99(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __concat(
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        mut a: *const u32,
        mut a_n: usize,
        mut b: *const u32,
        mut b_n: usize,
    ) {
        object!(string, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::reserve_44(
            LvalueRef::bind(&raw mut string),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(&raw mut string),
            a,
            a_n,
        );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(&raw mut string),
            b,
            b_n,
        );
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return, RvalueRef::bind(& mut string )) ;
        return;
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            (&mut (*this).empty_ as *mut u32)
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        if ((pos) > ((*this).size_)) {
            throwing___throw_out_of_range_76(what);
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        return if ((n) < (((*this).size_).wrapping_sub(pos))) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u32;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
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
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        if ({
            let _a: *const CxxAllocator<u32> = &(*this).allocator_;
            let _b: *const CxxAllocator<u32> = &(*other).allocator_;
            __cpp2rust_same_allocator_31(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            (*this).data_ = (*other).data_;
            (*this).size_ = (*other).size_;
            (*this).capacity_ = (*other).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
        } else {
            ({
                let _chars: *const u32  = ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_114 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ) .cast_const() ;
                let _n: usize = (*other).size_;
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , )
            });
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear(
                LvalueRef::bind(&raw mut (*other)),
            );
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        if ( ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { throwing___throw_length_error_79 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ( ( ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) ) ) ) && ( ( ( n ) > ( ( anon_97___local as usize ) ) ) ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let mut capacity : usize = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        ({
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut u32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let mut moved : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        ({
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const u32,
        mut n: usize,
    ) -> bool {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if !({
                        let _a: *const u32 =
                            &(*(*this).data_.offset(((pos).wrapping_add(i)) as isize));
                        let _b: *const u32 = &(*chars.offset((i) as isize));
                        char_traits_eq_98(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    unsafe fn __has(mut chars: *const u32, mut n: usize, mut c: u32) -> bool {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    if char_traits_eq_98(
                        LvalueRef::bind(&(*chars.offset((i) as isize))),
                        LvalueRef::bind(&c),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    unsafe fn __find_first(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        'loop_: while ((pos) < ((*this).size_)) {
            'for_body: {
                if ( ( ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( pos ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return pos ;
}
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    unsafe fn __find_last(
        this: LvalueRef<Const<Self>>,
        mut chars: *const u32,
        mut pos: usize,
        mut n: usize,
        mut in_: bool,
    ) -> usize {
        let this = (this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        {
            let mut i: usize = if ((pos) < ((*this).size_)) {
                (pos).wrapping_add(1_usize)
            } else {
                (*this).size_
            };
            'loop_: while ((i) > (0_usize)) {
                'for_body: {
                    if ( ( ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has ( chars , n , ( * ( * this ) . data_ . offset ( ( ( i ) . wrapping_sub ( 1_usize ) ) as isize ) ) , ) as i32 ) ) == ( ( in_ as i32 ) ) ) { return ( i ) . wrapping_sub ( 1_usize ) ;
}
                }
                i.prefix_dec();
            }
        }
        return (18446744073709551615 as usize);
    }
    pub unsafe fn append_61_class_std_reverse_iterator_char32_t_ptr__void(
        this: LvalueRef<Self>,
        mut first: std_reverse_iterator_char32_t_ptr_,
        mut last: std_reverse_iterator_char32_t_ptr_,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while ({
            let _a: *const std_reverse_iterator_char32_t_ptr_ = &first;
            operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            'for_body: {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( * ((std_reverse_iterator_char32_t_ptr_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut u32 ) ) , ) ;
            }
            std_reverse_iterator_char32_t_ptr_::operator_inc_8(LvalueRef::bind(&raw mut first));
        }
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        ({
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ );
        if (((this).cast_const()) != (other)) {
            if ({
                let _a: *const CxxAllocator<u32> = &(*this).allocator_;
                let _b: *const CxxAllocator<u32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_49(LvalueRef::bind(_a), LvalueRef::bind(_b))
            }) {
                ({
                    let _allocated: *mut u32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                });
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<u32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<u32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_52(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_72 ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        let other = (other.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
        return LvalueRef ::bind ( ((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::assign_73 ( LvalueRef::bind(this ) , RvalueRef ::bind ( other ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ ) ) ;
    }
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) { let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) { let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(&raw mut (*&raw mut (*this).value).0, RvalueRef::bind(key )) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i32 ) ;
} ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        i32,
    ),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >>, ) { let _a0 = (_a0.as_ptr() as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_next_bucket_count_100(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*libcc2rs::LazyStatic::get(&raw mut small_101))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*libcc2rs::LazyStatic::get(&raw mut primes_102))[((first).wrapping_add(half))]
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
        ((*libcc2rs::LazyStatic::get(&raw mut primes_102))[(first)] as usize)
    } else {
        ((n) | (1_usize))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ( * this ) ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___true_ { type DifferenceType = isize ; type ValueType = (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Pointer = *const (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ; type Reference = LvalueRef<Const<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn operator_ne_103(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ );
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    equal_:
        std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___,
    allocator_: CxxAllocator<(
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        i32,
    )>,
}
impl std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, equal: LvalueRef<Const<std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >>, allocator: LvalueRef<Const<CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> >>, ) { let hash = (hash.as_ptr() as *const std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ); let equal = (equal.as_ptr() as *const std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ ); let allocator = (allocator.as_ptr() as *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_26 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); return std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__count_81_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); __cpp2rust_delete_22 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( { let _a: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_32 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_32: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = & position ; temporary!(__tmp_32 = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_103 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_32 ) , ) } ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool)  = ZeroInitialization::zero_init(); ( { let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__  = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __v , _node , ) } ) ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut count : usize = __cpp2rust_next_bucket_count_100 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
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
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut code : usize = std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( (({ let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_::constructor_2(&raw mut __v, (base_ptr!(found , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ), (false )) ) ;
return ;
;
} } __return .write ( ((std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(this ) , node , code , ) ), (true )) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_69_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args_0 = (args_0.as_ptr() as *mut std___cpp2rust_mapped ); let args_1 = (args_1.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); return __cpp2rust_new_node_17 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_69_struct_std_pair_const_class_std_basic_string_wchar_t___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let args = (args.as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ); return __cpp2rust_new_node_18 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __count_81_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut link : *mut std___cpp2rust_hash_link = (base_ptr!(( { let _key: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = key ; let _code: usize  = std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , LvalueRef ::bind ( key ) , ) ; std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ;
;
;
let mut count : usize = 0_usize ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ) { count .prefix_inc() ;
link = ( * link ) . next ;
} return count ;
} unsafe fn __find_82_class_std_basic_string_wchar_t_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let key = (key.as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
( { let _allocator: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_53 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if ( { let _a: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { ( { let _allocator: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) } ) ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_101: libcc2rs::LazyStatic<[u32; 14]> = libcc2rs::LazyStatic::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_102: libcc2rs::LazyStatic<[u32; 239]> = libcc2rs::LazyStatic::new(|| unsafe {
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
pub struct std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub __base : std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_> for std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___> for std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_ ) -> *mut std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___, __base) as *mut std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ) } }
impl std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { { temporary!(__tmp_33: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());temporary!(__tmp_34: std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());temporary!(__tmp_35: CxxAllocator<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32)> = ZeroInitialization::zero_init());std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_1(&raw mut (*this).__base, 0_usize , LvalueRef::bind(temporary!(__tmp_33 = <std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_34 = <std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ) ), LvalueRef::bind(temporary!(__tmp_35 = CxxAllocator::zero_init() ) )) } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ >, ) -> LvalueRef<i32 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); let key = (key.as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ); let mut code : usize = std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , LvalueRef ::bind ( key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__ = std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__find_82_class_std_basic_string_wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_36: std___cpp2rust_mapped = ZeroInitialization::zero_init());node = ( { temporary!(__tmp_36 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__new_69_struct_std___cpp2rust_mapped_class_std_basic_string_wchar_t_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_36 ) , RvalueRef ::bind ( key ) , ) } ) } ;
std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
pub unsafe fn show_104(
    s: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let s = (s.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
    libc::printf(
        c"%zu:".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const (*s)),
        )),
    );
    {
        let mut __begin0: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25(
                LvalueRef::bind(&raw const (*s)),
            );
        let mut __end0: *const i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                LvalueRef::bind(&raw const (*s)),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: i32 = (*__begin0);
            libc::printf(c" %x".as_ptr() as *const libc::c_char, (c as u32));
        }
    }
    libc::printf(
        c" [%u]\n".as_ptr() as *const libc::c_char,
        ((*std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
            LvalueRef::bind(&raw const (*s)),
        )
        .offset(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const (*s)),
            )) as isize,
        )) as u32),
    );
}
pub unsafe fn show_105(s: LvalueRef<Const<Vec<libc::c_char>>>) {
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    libc::printf(c"%zu:".as_ptr() as *const libc::c_char, ((*s).len() - 1));
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().cast_mut());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((*s).as_ptr().add((*s).len() - 1).cast_mut());
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                (*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const libc::c_char));
            libc::printf(c" %x".as_ptr() as *const libc::c_char, (c as u32));
        }
    }
    libc::printf(
        c" [%u]\n".as_ptr() as *const libc::c_char,
        ((*(*s).as_ptr().offset(((*s).len() - 1) as isize)) as u32),
    );
}
pub unsafe fn show_106(
    s: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) {
    let s = (s.as_ptr()
        as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__);
    libc::printf(
        c"%zu:".as_ptr() as *const libc::c_char,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size(
            LvalueRef::bind(&raw const (*s)),
        )),
    );
    {
        let mut __begin0 : *const u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_25 ( LvalueRef::bind(&raw const ( * s ) ) , ) ;
        let mut __end0: *const u16 =
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_27(
                LvalueRef::bind(&raw const (*s)),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: u16 = (*__begin0);
            libc::printf(c" %x".as_ptr() as *const libc::c_char, (c as u32));
        }
    }
    libc::printf(
        c" [%u]\n".as_ptr() as *const libc::c_char,
        ((*std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::c_str(
            LvalueRef::bind(&raw const (*s)),
        )
        .offset(
            (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size(
                LvalueRef::bind(&raw const (*s)),
            )) as isize,
        )) as u32),
    );
}
pub unsafe fn show_107(
    s: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) {
    let s = (s.as_ptr()
        as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__);
    libc::printf(
        c"%zu:".as_ptr() as *const libc::c_char,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
            LvalueRef::bind(&raw const (*s)),
        )),
    );
    {
        let mut __begin0 : *const u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_25 ( LvalueRef::bind(&raw const ( * s ) ) , ) ;
        let mut __end0: *const u32 =
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_27(
                LvalueRef::bind(&raw const (*s)),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: u32 = (*__begin0);
            libc::printf(c" %x".as_ptr() as *const libc::c_char, (c));
        }
    }
    libc::printf(
        c" [%u]\n".as_ptr() as *const libc::c_char,
        (*std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::c_str(
            LvalueRef::bind(&raw const (*s)),
        )
        .offset(
            (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
                LvalueRef::bind(&raw const (*s)),
            )) as isize,
        )),
    );
}
pub unsafe fn test_108(mut abc: *const i32, mut cd: *const i32) {
    object!(
        a,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |a| {
            temporary!(__tmp_37: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(a, abc , LvalueRef::bind(temporary!(__tmp_37 = CxxAllocator::zero_init() ) ))
        }
    );
    object!(
        e,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    show_104(LvalueRef::bind(&a));
    show_104(LvalueRef::bind(&e));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_66 ( LvalueRef::bind(&raw mut a ) , cd , ) ;
    ({
        let _other: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & a ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut a ) , LvalueRef ::bind ( _other ) , )
    });
    show_104(LvalueRef::bind(&a));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
        LvalueRef::bind(&raw mut a),
        3_usize,
        (*abc.offset((0) as isize)),
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
        LvalueRef::bind(&raw mut a),
        (*cd.offset((1) as isize)),
    );
    show_104(LvalueRef::bind(&a));
    libc::printf(
        c"%zu %zu %zu %d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            0_usize,
        )),
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rfind_126(
            LvalueRef::bind(&raw const a),
            cd,
            (18446744073709551615 as usize),
        )),
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_124(
            LvalueRef::bind(&raw const a),
            (*abc.offset((2) as isize)),
            0_usize,
        )),
        (((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            9_usize,
        )) == (18446744073709551615 as usize)) as i32),
    );
    libc:: printf ( c"%zu %zu %zu %zu\n" .as_ptr() as *const libc::c_char , ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_of_129 ( LvalueRef::bind(&raw const a ) , cd , 0_usize , ) ) , ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_of_135 ( LvalueRef::bind(&raw const a ) , abc , (18446744073709551615 as usize ) , ) ) , ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_first_not_of_132 ( LvalueRef::bind(&raw const a ) , abc , 0_usize , ) ) , ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::find_last_not_of_138 ( LvalueRef::bind(&raw const a ) , cd , (18446744073709551615 as usize ) , ) ) , ) ;
    object!(
        b,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |b| std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr(
            LvalueRef::bind(&raw const a),
            b,
            2_usize,
            4_usize,
        )
    );
    show_104(LvalueRef::bind(&b));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_85(
        LvalueRef::bind(&raw mut b),
        1_usize,
        LvalueRef::bind(&a),
        0_usize,
        2_usize,
    );
    show_104(LvalueRef::bind(&b));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93(
        LvalueRef::bind(&raw mut b),
        0_usize,
        1_usize,
    );
    show_104(LvalueRef::bind(&b));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_97(
        LvalueRef::bind(&raw mut b),
        1_usize,
        2_usize,
        abc,
    );
    show_104(LvalueRef::bind(&b));
    ({
        let _position: *const i32 =
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(&raw mut b),
            ))
            .cast_const();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_88(
            LvalueRef::bind(&raw mut b),
            _position,
            2_usize,
            (*cd.offset((0) as isize)),
        )
    });
    show_104(LvalueRef::bind(&b));
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & a ;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & a ;
            operator_lt_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & b ;
            operator_lt_4(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }) as i32),
        (({
            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & a ;
            operator_ne_73(LvalueRef::bind(_a), abc)
        }) as i32),
    );
    {
        temporary!(__tmp_38: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_38,
                ({
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & a ;
                    operator_add_69(&raw mut __tmp_38, LvalueRef::bind(_a), LvalueRef::bind(&b))
                })
            );
            show_104(LvalueRef::bind(&mut __tmp_38))
        })
    };
    {
        temporary!(__tmp_39: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_39,
                ({
                    let _a: *const i32 = abc;
                    operator_add_70(&raw mut __tmp_39, _a, LvalueRef::bind(&b))
                })
            );
            show_104(LvalueRef::bind(&mut __tmp_39))
        })
    };
    {
        temporary!(__tmp_40: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_40,
                ({
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & b ;
                    operator_add_71(
                        &raw mut __tmp_40,
                        LvalueRef::bind(_a),
                        (*cd.offset((0) as isize)),
                    )
                })
            );
            show_104(LvalueRef::bind(&mut __tmp_40))
        })
    };
    {
        temporary!(__tmp_41: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_41,
                ({
                    let _a: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & mut b ;
                    operator_add_72(&raw mut __tmp_41, RvalueRef::bind(_a), cd)
                })
            );
            show_104(LvalueRef::bind(&mut __tmp_41))
        })
    };
    object!(
        m,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            RvalueRef::bind(&mut a)
        )
    );
    show_104(LvalueRef::bind(&m));
    show_104(LvalueRef::bind(&a));
    assign!(a = m);
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::operator_assign_19(
        LvalueRef::bind(&raw mut m),
        abc,
    );
    swap((&mut a).bind_lvalue(), (&mut m).bind_lvalue());
    show_104(LvalueRef::bind(&a));
    show_104(LvalueRef::bind(&m));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
        LvalueRef::bind(&raw mut m),
        3_usize,
    );
    show_104(LvalueRef::bind(&m));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
        LvalueRef::bind(&raw mut m),
        5_usize,
        (*cd.offset((1) as isize)),
    );
    show_104(LvalueRef::bind(&m));
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::clear(
        LvalueRef::bind(&raw mut m),
    );
    show_104(LvalueRef::bind(&m));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::empty(
            LvalueRef::bind(&raw const m),
        ) as i32),
    );
    {
        temporary!(__tmp_42: *mut i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_43: *mut i32 = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_42 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let __last = (temporary!(__tmp_43 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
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
    ({
        let _first: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(&raw mut a),
            );
        let _last: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                LvalueRef::bind(&raw mut a),
            );
        reverse_109(_first, _last)
    });
    show_104(LvalueRef::bind(&a));
    {
        temporary!(__tmp_45: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_44, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_44, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rbegin_28 ( LvalueRef::bind(&raw mut a ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rend_30 ( LvalueRef::bind(&raw mut a ) , ) , LvalueRef::bind(temporary!(__tmp_45 = CxxAllocator::zero_init() ) )) );
            show_104(LvalueRef::bind(&mut __tmp_44))
        })
    };
    ({
        let _first: *const i32  = ( ( { let _first: *mut i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) ; let _last: *mut i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) ; remove_110 ( _first , _last , LvalueRef ::bind ( & ( * abc . offset ( ( 0 ) as isize ) ) ) , ) } ) ) .cast_const() ;
        let _last: *const i32 =
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                LvalueRef::bind(&raw mut a),
            ))
            .cast_const();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_95(
            LvalueRef::bind(&raw mut a),
            _first,
            _last,
        )
    });
    show_104(LvalueRef::bind(&a));
    object!(k, std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_1());
    {
        temporary!(__tmp_47: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_46, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_46, abc , LvalueRef::bind(temporary!(__tmp_47 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_46 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_49: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_48, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_48, cd , LvalueRef::bind(temporary!(__tmp_49 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_48 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
    };
    {
        temporary!(__tmp_51: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_50, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_50, abc , LvalueRef::bind(temporary!(__tmp_51 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_50 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
    };
    {
        let mut __begin0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        let mut __end0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ = std___cpp2rust_tree_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_less_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::end_21 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_  = & __begin0 ;
            operator_ne_62(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let p : *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).1));
                show_104(LvalueRef::bind(&(*p).0));
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_150(
            LvalueRef::bind(&raw const a),
            1_usize,
            1_usize,
            cd,
        )),
    );
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::at_50(
            LvalueRef::bind(&raw mut a),
            99_usize,
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let x: *mut std_exception = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        {
            temporary!(__tmp_52: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_52, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_52 , 99_usize , (18446744073709551615 as usize ) , ) );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                let x: *mut std_out_of_range = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_111(mut abc: *const u16, mut cd: *const u16) {
    object!(
        a,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__),
        |a| {
            temporary!(__tmp_53: CxxAllocator<u16> = ZeroInitialization::zero_init());
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(a, abc , LvalueRef::bind(temporary!(__tmp_53 = CxxAllocator::zero_init() ) ))
        }
    );
    object!(e, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1());
    show_106(LvalueRef::bind(&a));
    show_106(LvalueRef::bind(&e));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_add_assign_66 ( LvalueRef::bind(&raw mut a ) , cd , ) ;
    ({
        let _other: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & a ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut a ) , LvalueRef ::bind ( _other ) , )
    });
    show_106(LvalueRef::bind(&a));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
        LvalueRef::bind(&raw mut a),
        3_usize,
        (*abc.offset((0) as isize)),
    );
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back(
        LvalueRef::bind(&raw mut a),
        (*cd.offset((1) as isize)),
    );
    show_106(LvalueRef::bind(&a));
    libc::printf(
        c"%zu %zu %zu %d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            0_usize,
        )),
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rfind_126(
            LvalueRef::bind(&raw const a),
            cd,
            (18446744073709551615 as usize),
        )),
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_124(
            LvalueRef::bind(&raw const a),
            (*abc.offset((2) as isize)),
            0_usize,
        )),
        (((std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            9_usize,
        )) == (18446744073709551615 as usize)) as i32),
    );
    libc:: printf ( c"%zu %zu %zu %zu\n" .as_ptr() as *const libc::c_char , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_of_129 ( LvalueRef::bind(&raw const a ) , cd , 0_usize , ) ) , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_of_135 ( LvalueRef::bind(&raw const a ) , abc , (18446744073709551615 as usize ) , ) ) , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_first_not_of_132 ( LvalueRef::bind(&raw const a ) , abc , 0_usize , ) ) , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::find_last_not_of_138 ( LvalueRef::bind(&raw const a ) , cd , (18446744073709551615 as usize ) , ) ) , ) ;
    object!(
        b,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__),
        |b| std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::substr(
            LvalueRef::bind(&raw const a),
            b,
            2_usize,
            4_usize,
        )
    );
    show_106(LvalueRef::bind(&b));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_85(
        LvalueRef::bind(&raw mut b),
        1_usize,
        LvalueRef::bind(&a),
        0_usize,
        2_usize,
    );
    show_106(LvalueRef::bind(&b));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_93(
        LvalueRef::bind(&raw mut b),
        0_usize,
        1_usize,
    );
    show_106(LvalueRef::bind(&b));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::replace_97(
        LvalueRef::bind(&raw mut b),
        1_usize,
        2_usize,
        abc,
    );
    show_106(LvalueRef::bind(&b));
    ({
        let _position: *const u16  = ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(&raw mut b ) , ) ) .cast_const() ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::insert_88(
            LvalueRef::bind(&raw mut b),
            _position,
            2_usize,
            (*cd.offset((0) as isize)),
        )
    });
    show_106(LvalueRef::bind(&b));
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & a ;
            operator_eq_85(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & a ;
            operator_lt_5(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & b ;
            operator_lt_5(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }) as i32),
        (({
            let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & a ;
            operator_ne_86(LvalueRef::bind(_a), abc)
        }) as i32),
    );
    {
        temporary!(__tmp_54: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_54,
                ({
                    let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & a ;
                    operator_add_81(&raw mut __tmp_54, LvalueRef::bind(_a), LvalueRef::bind(&b))
                })
            );
            show_106(LvalueRef::bind(&mut __tmp_54))
        })
    };
    {
        temporary!(__tmp_55: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_55,
                ({
                    let _a: *const u16 = abc;
                    operator_add_82(&raw mut __tmp_55, _a, LvalueRef::bind(&b))
                })
            );
            show_106(LvalueRef::bind(&mut __tmp_55))
        })
    };
    {
        temporary!(__tmp_56: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_56,
                ({
                    let _a: *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & b ;
                    operator_add_83(
                        &raw mut __tmp_56,
                        LvalueRef::bind(_a),
                        (*cd.offset((0) as isize)),
                    )
                })
            );
            show_106(LvalueRef::bind(&mut __tmp_56))
        })
    };
    {
        temporary!(__tmp_57: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_57,
                ({
                    let _a: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = & mut b ;
                    operator_add_84(&raw mut __tmp_57, RvalueRef::bind(_a), cd)
                })
            );
            show_106(LvalueRef::bind(&mut __tmp_57))
        })
    };
    object!(m, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(RvalueRef::bind(& mut a )));
    show_106(LvalueRef::bind(&m));
    show_106(LvalueRef::bind(&a));
    assign!(a = m);
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ :: operator_assign_19 ( LvalueRef::bind(&raw mut m ) , abc , ) ;
    swap((&mut a).bind_lvalue(), (&mut m).bind_lvalue());
    show_106(LvalueRef::bind(&a));
    show_106(LvalueRef::bind(&m));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_42(
        LvalueRef::bind(&raw mut m),
        3_usize,
    );
    show_106(LvalueRef::bind(&m));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::resize_41(
        LvalueRef::bind(&raw mut m),
        5_usize,
        (*cd.offset((1) as isize)),
    );
    show_106(LvalueRef::bind(&m));
    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::clear(
        LvalueRef::bind(&raw mut m),
    );
    show_106(LvalueRef::bind(&m));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::empty(
            LvalueRef::bind(&raw const m),
        ) as i32),
    );
    {
        temporary!(__tmp_58: *mut u16 = ZeroInitialization::zero_init());
        temporary!(__tmp_59: *mut u16 = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_58 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let __last = (temporary!(__tmp_59 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut u16 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const u16;
                let __b = __at(__y) as *const u16;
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
    ({
        let _first: *mut u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) ;
        let _last: *mut u16 =
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26(
                LvalueRef::bind(&raw mut a),
            );
        reverse_112(_first, _last)
    });
    show_106(LvalueRef::bind(&a));
    {
        temporary!(__tmp_61: CxxAllocator<u16> = ZeroInitialization::zero_init());
        temporary!(__tmp_60: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_60, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_12_1(&raw mut __tmp_60, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rbegin_28 ( LvalueRef::bind(&raw mut a ) , ) , std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::rend_30 ( LvalueRef::bind(&raw mut a ) , ) , LvalueRef::bind(temporary!(__tmp_61 = CxxAllocator::zero_init() ) )) );
            show_106(LvalueRef::bind(&mut __tmp_60))
        })
    };
    ({
        let _first: *const u16  = ( ( { let _first: *mut u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) ; let _last: *mut u16  = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) ; remove_113 ( _first , _last , LvalueRef ::bind ( & ( * abc . offset ( ( 0 ) as isize ) ) ) , ) } ) ) .cast_const() ;
        let _last: *const u16  = ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) ) .cast_const() ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::erase_95(
            LvalueRef::bind(&raw mut a),
            _first,
            _last,
        )
    });
    show_106(LvalueRef::bind(&a));
    object!(k, std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___::constructor_1());
    {
        temporary!(__tmp_63: CxxAllocator<u16> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_62, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(&raw mut __tmp_62, abc , LvalueRef::bind(temporary!(__tmp_63 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_62 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_65: CxxAllocator<u16> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_64, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(&raw mut __tmp_64, cd , LvalueRef::bind(temporary!(__tmp_65 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_64 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
    };
    {
        temporary!(__tmp_67: CxxAllocator<u16> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_66, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(&raw mut __tmp_66, abc , LvalueRef::bind(temporary!(__tmp_67 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int__std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_66 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
    };
    {
        let mut __begin0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        let mut __end0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ = std___cpp2rust_tree_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std___cpp2rust_key_of_map_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___std_less_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t_____std_allocator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int____true_::end_21 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_  = & __begin0 ;
            operator_ne_63(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let p : *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).1));
                show_106(LvalueRef::bind(&(*p).0));
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::compare_150 ( LvalueRef::bind(&raw const a ) , 1_usize , 1_usize , cd , ) ) , ) ;
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::at_50(
            LvalueRef::bind(&raw mut a),
            99_usize,
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let x: *mut std_exception = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        {
            temporary!(__tmp_68: std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_68, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::substr ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_68 , 99_usize , (18446744073709551615 as usize ) , ) );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                let x: *mut std_out_of_range = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub unsafe fn test_114(mut abc: *const u32, mut cd: *const u32) {
    object!(
        a,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__),
        |a| {
            temporary!(__tmp_69: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(a, abc , LvalueRef::bind(temporary!(__tmp_69 = CxxAllocator::zero_init() ) ))
        }
    );
    object!(e, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
    show_107(LvalueRef::bind(&a));
    show_107(LvalueRef::bind(&e));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_66 ( LvalueRef::bind(&raw mut a ) , cd , ) ;
    ({
        let _other: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & a ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut a ) , LvalueRef ::bind ( _other ) , )
    });
    show_107(LvalueRef::bind(&a));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
        LvalueRef::bind(&raw mut a),
        3_usize,
        (*abc.offset((0) as isize)),
    );
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back(
        LvalueRef::bind(&raw mut a),
        (*cd.offset((1) as isize)),
    );
    show_107(LvalueRef::bind(&a));
    libc::printf(
        c"%zu %zu %zu %d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            0_usize,
        )),
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rfind_126(
            LvalueRef::bind(&raw const a),
            cd,
            (18446744073709551615 as usize),
        )),
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_124(
            LvalueRef::bind(&raw const a),
            (*abc.offset((2) as isize)),
            0_usize,
        )),
        (((std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_123(
            LvalueRef::bind(&raw const a),
            cd,
            9_usize,
        )) == (18446744073709551615 as usize)) as i32),
    );
    libc:: printf ( c"%zu %zu %zu %zu\n" .as_ptr() as *const libc::c_char , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_of_129 ( LvalueRef::bind(&raw const a ) , cd , 0_usize , ) ) , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_of_135 ( LvalueRef::bind(&raw const a ) , abc , (18446744073709551615 as usize ) , ) ) , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_first_not_of_132 ( LvalueRef::bind(&raw const a ) , abc , 0_usize , ) ) , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_last_not_of_138 ( LvalueRef::bind(&raw const a ) , cd , (18446744073709551615 as usize ) , ) ) , ) ;
    object!(
        b,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__),
        |b| std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::substr(
            LvalueRef::bind(&raw const a),
            b,
            2_usize,
            4_usize,
        )
    );
    show_107(LvalueRef::bind(&b));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_85(
        LvalueRef::bind(&raw mut b),
        1_usize,
        LvalueRef::bind(&a),
        0_usize,
        2_usize,
    );
    show_107(LvalueRef::bind(&b));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_93(
        LvalueRef::bind(&raw mut b),
        0_usize,
        1_usize,
    );
    show_107(LvalueRef::bind(&b));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::replace_97(
        LvalueRef::bind(&raw mut b),
        1_usize,
        2_usize,
        abc,
    );
    show_107(LvalueRef::bind(&b));
    ({
        let _position: *const u32  = ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(&raw mut b ) , ) ) .cast_const() ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::insert_88(
            LvalueRef::bind(&raw mut b),
            _position,
            2_usize,
            (*cd.offset((0) as isize)),
        )
    });
    show_107(LvalueRef::bind(&b));
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (({
            let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & a ;
            operator_eq_95(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & a ;
            operator_lt_6(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32),
        (({
            let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & b ;
            operator_lt_6(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }) as i32),
        (({
            let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & a ;
            operator_ne_96(LvalueRef::bind(_a), abc)
        }) as i32),
    );
    {
        temporary!(__tmp_70: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_70,
                ({
                    let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & a ;
                    operator_add_91(&raw mut __tmp_70, LvalueRef::bind(_a), LvalueRef::bind(&b))
                })
            );
            show_107(LvalueRef::bind(&mut __tmp_70))
        })
    };
    {
        temporary!(__tmp_71: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_71,
                ({
                    let _a: *const u32 = abc;
                    operator_add_92(&raw mut __tmp_71, _a, LvalueRef::bind(&b))
                })
            );
            show_107(LvalueRef::bind(&mut __tmp_71))
        })
    };
    {
        temporary!(__tmp_72: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_72,
                ({
                    let _a: *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & b ;
                    operator_add_93(
                        &raw mut __tmp_72,
                        LvalueRef::bind(_a),
                        (*cd.offset((0) as isize)),
                    )
                })
            );
            show_107(LvalueRef::bind(&mut __tmp_72))
        })
    };
    {
        temporary!(__tmp_73: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_73,
                ({
                    let _a: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  = & mut b ;
                    operator_add_94(&raw mut __tmp_73, RvalueRef::bind(_a), cd)
                })
            );
            show_107(LvalueRef::bind(&mut __tmp_73))
        })
    };
    object!(m, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(RvalueRef::bind(& mut a )));
    show_107(LvalueRef::bind(&m));
    show_107(LvalueRef::bind(&a));
    assign!(a = m);
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_assign_19 ( LvalueRef::bind(&raw mut m ) , abc , ) ;
    swap((&mut a).bind_lvalue(), (&mut m).bind_lvalue());
    show_107(LvalueRef::bind(&a));
    show_107(LvalueRef::bind(&m));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_42(
        LvalueRef::bind(&raw mut m),
        3_usize,
    );
    show_107(LvalueRef::bind(&m));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::resize_41(
        LvalueRef::bind(&raw mut m),
        5_usize,
        (*cd.offset((1) as isize)),
    );
    show_107(LvalueRef::bind(&m));
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::clear(
        LvalueRef::bind(&raw mut m),
    );
    show_107(LvalueRef::bind(&m));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::empty(
            LvalueRef::bind(&raw const m),
        ) as i32),
    );
    {
        temporary!(__tmp_74: *mut u32 = ZeroInitialization::zero_init());
        temporary!(__tmp_75: *mut u32 = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_74 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let __last = (temporary!(__tmp_75 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) )).bind_parameter_object().as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut u32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const u32;
                let __b = __at(__y) as *const u32;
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
    ({
        let _first: *mut u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) ;
        let _last: *mut u32 =
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26(
                LvalueRef::bind(&raw mut a),
            );
        reverse_115(_first, _last)
    });
    show_107(LvalueRef::bind(&a));
    {
        temporary!(__tmp_77: CxxAllocator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_76, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(&raw mut __tmp_76, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rbegin_28 ( LvalueRef::bind(&raw mut a ) , ) , std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::rend_30 ( LvalueRef::bind(&raw mut a ) , ) , LvalueRef::bind(temporary!(__tmp_77 = CxxAllocator::zero_init() ) )) );
            show_107(LvalueRef::bind(&mut __tmp_76))
        })
    };
    ({
        let _first: *const u32  = ( ( { let _first: *mut u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::begin_24 ( LvalueRef::bind(&raw mut a ) , ) ; let _last: *mut u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) ; remove_116 ( _first , _last , LvalueRef ::bind ( & ( * abc . offset ( ( 0 ) as isize ) ) ) , ) } ) ) .cast_const() ;
        let _last: *const u32  = ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::end_26 ( LvalueRef::bind(&raw mut a ) , ) ) .cast_const() ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::erase_95(
            LvalueRef::bind(&raw mut a),
            _first,
            _last,
        )
    });
    show_107(LvalueRef::bind(&a));
    object!(k, std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___::constructor_1());
    {
        temporary!(__tmp_79: CxxAllocator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_78, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(&raw mut __tmp_78, abc , LvalueRef::bind(temporary!(__tmp_79 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_78 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 1
    };
    {
        temporary!(__tmp_81: CxxAllocator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_80: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_80, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(&raw mut __tmp_80, cd , LvalueRef::bind(temporary!(__tmp_81 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_80 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 2
    };
    {
        temporary!(__tmp_83: CxxAllocator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_82: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_82, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(&raw mut __tmp_82, abc , LvalueRef::bind(temporary!(__tmp_83 = CxxAllocator::zero_init() ) )) ); std_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int__std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___ :: operator_index_4 ( LvalueRef::bind(&raw mut k ) , RvalueRef ::bind ( & mut __tmp_82 ) , ) } ) ).as_ptr() as *mut i32 ) ) .postfix_inc()
    };
    {
        let mut __begin0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::begin_18 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        let mut __end0 : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ = std___cpp2rust_tree_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std___cpp2rust_key_of_map_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___std_less_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t_____std_allocator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int____true_::end_21 ( LvalueRef::bind(&raw mut k . __base ) , ) ;
        'loop_: while ({
            let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_  = & __begin0 ;
            operator_ne_64(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        }) {
            'for_body: {
                let p : *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) = & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ).as_ptr() as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ) ) ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, ((*p).1));
                show_107(LvalueRef::bind(&(*p).0));
            }
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
        }
    }
    libc:: printf ( c"%d\n" .as_ptr() as *const libc::c_char , ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::compare_150 ( LvalueRef::bind(&raw const a ) , 1_usize , 1_usize , cd , ) ) , ) ;
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::at_50(
            LvalueRef::bind(&raw mut a),
            99_usize,
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_exception>("St9exception") {
                let x: *mut std_exception = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St12out_of_range"], || unsafe {
        {
            temporary!(__tmp_84: std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_84, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::substr ( LvalueRef::bind(&raw const a ) , &raw mut __tmp_84 , 99_usize , (18446744073709551615 as usize ) , ) );
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_out_of_range>("St12out_of_range") {
                let x: *mut std_out_of_range = __thrown;
                libc::puts((c"range".as_ptr()));
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_108(
        [97 as i32, 98 as i32, 99 as i32, 0 as i32].as_ptr(),
        [99 as i32, 100 as i32, 0 as i32].as_ptr(),
    );
    test_111(
        [97 as u16, 98 as u16, 99 as u16, 0 as u16].as_ptr(),
        [99 as u16, 100 as u16, 0 as u16].as_ptr(),
    );
    test_114(
        [97 as u32, 98 as u32, 99 as u32, 0 as u32].as_ptr(),
        [99 as u32, 100 as u32, 0 as u32].as_ptr(),
    );
    object!(
        v,
        (CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>),
        |v| {
            temporary!(__tmp_86: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_87: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_88: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: [ std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ; 3] = ZeroInitialization::zero_init());
            Constructor::construct((v), ((& mut (CxxInitializerList::new(((temporary!(__tmp_85, { let mut _elements = ::libcc2rs::ElementsGuard::new({ let __first = &raw mut (*&raw mut __tmp_85)[0]; move |__i| { Destructible::destroy(ReferenceBinding::bind_lvalue(__first.add(__i))); } }); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut (*&raw mut __tmp_85)[0], [122 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_86 = CxxAllocator::zero_init() ) )) ;
_elements.constructed(); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut (*&raw mut __tmp_85)[1], [121 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_87 = CxxAllocator::zero_init() ) )) ;
_elements.constructed(); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut (*&raw mut __tmp_85)[2], [120 as i32 , 120 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_88 = CxxAllocator::zero_init() ) )) ;
_elements.constructed(); } )  as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ )), 3) )).bind_parameter_object(),))
        }
    );
    {
        temporary!(__tmp_89: RandomAccessIterator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> = ZeroInitialization::zero_init());
        temporary!(__tmp_90: RandomAccessIterator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_89 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_90 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  { Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const()).as_ptr() };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| { let __a = __at(__x) as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ; let __b = __at(__y) as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ; if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) { std::cmp::Ordering::Less } else if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { std::cmp::Ordering::Greater } else { std::cmp::Ordering::Equal } });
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
        let mut __begin1: RandomAccessIterator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = (v).begin();
        let mut __end1: RandomAccessIterator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let s : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = & mut ( * ((Indirection::indirection((& mut __begin1 ).bind_lvalue_const())).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
            show_104(LvalueRef::bind(s));
        }
    }
    object!(um, std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___::constructor_1());
    {
        temporary!(__tmp_92: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        ( * ((( { temporary!(__tmp_91, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_91, [107 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_92 = CxxAllocator::zero_init() ) )) ); std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut um ) , RvalueRef ::bind ( & mut __tmp_91 ) , ) } ) ).as_ptr() as *mut i32 ) ) = 4
    };
    {
        temporary!(__tmp_94: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        temporary!(__tmp_96: CxxAllocator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %zu\n" .as_ptr() as *const libc::c_char , ( ( * ((( { temporary!(__tmp_93, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_93, [107 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_94 = CxxAllocator::zero_init() ) )) ); std_unordered_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int__std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___ :: operator_index_3 ( LvalueRef::bind(&raw mut um ) , RvalueRef ::bind ( & mut __tmp_93 ) , ) } ) ).as_ptr() as *mut i32 ) ) ) , ( ( { temporary!(__tmp_95, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_95, [106 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_96 = CxxAllocator::zero_init() ) )) ); std___cpp2rust_hash_table_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std___cpp2rust_key_of_map_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t_____std_allocator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int____true_::count ( LvalueRef::bind(&raw const um . __base ) , LvalueRef ::bind ( & mut __tmp_95 ) , ) } ) ) , )
    };
    object!(
        w,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |w| {
            temporary!(__tmp_98: [ i32 ; 2] = ZeroInitialization::zero_init());
            temporary!(__tmp_97: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_99: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_13(w, ParameterObject::bind(temporary!(__tmp_97 = CxxInitializerList::new(((temporary!(__tmp_98 = [ ( 97 as i32 ) , ( 98 as i32 ) , ] )  as *const i32 )), 2) )) , LvalueRef::bind(temporary!(__tmp_99 = CxxAllocator::zero_init() ) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::operator_assign_20(
        LvalueRef::bind(&raw mut w),
        (99 as i32),
    );
    {
        temporary!(__tmp_101: [ i32 ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_100: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_100 = CxxInitializerList::new(
                    (temporary!(__tmp_101 = [(100 as i32), (101 as i32),]) as *const i32),
                    2
                )
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_assign_21 ( LvalueRef::bind(&raw mut w ) , ParameterObject::bind(& mut __tmp_100) , )
        })
    };
    show_104(LvalueRef::bind(&w));
    {
        temporary!(__tmp_103: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_102: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_102,
                ({
                    let _first: *mut i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut w ) , ) ;
                    let _last: *mut i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26 ( LvalueRef::bind(&raw mut w ) , ) ;
                    temporary!(__tmp_103 = CxxAllocator::zero_init());
                    basic_string_construct_117(
                        &raw mut __tmp_102,
                        _first,
                        _last,
                        LvalueRef::bind(&mut __tmp_103),
                    )
                })
            );
            show_105(LvalueRef::bind(&mut __tmp_102))
        })
    };
    0
}
pub unsafe fn iter_swap_118(mut a: *mut i32, mut b: *mut i32) {
    swap((a).bind_lvalue(), (b).bind_lvalue());
}
pub unsafe fn iter_swap_119(mut a: *mut u16, mut b: *mut u16) {
    swap((a).bind_lvalue(), (b).bind_lvalue());
}
pub unsafe fn iter_swap_120(mut a: *mut u32, mut b: *mut u32) {
    swap((a).bind_lvalue(), (b).bind_lvalue());
}
pub unsafe fn remove_110(
    mut first: *mut i32,
    mut last: *mut i32,
    value: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let value = (value.as_ptr() as *const i32);
    'loop_: while ((first) != (last)) && (!((*first) == (*value))) {
        first.prefix_inc();
    }
    if ((first) == (last)) {
        return first;
    }
    let mut out: *mut i32 = first;
    first.prefix_inc();
    'loop_: while ((first) != (last)) {
        'for_body: {
            if !((*first) == (*value)) {
                (*out) = (*first);
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub unsafe fn remove_113(
    mut first: *mut u16,
    mut last: *mut u16,
    value: LvalueRef<Const<u16>>,
) -> *mut u16 {
    let value = (value.as_ptr() as *const u16);
    'loop_: while ((first) != (last)) && (!(((*first) as i32) == ((*value) as i32))) {
        first.prefix_inc();
    }
    if ((first) == (last)) {
        return first;
    }
    let mut out: *mut u16 = first;
    first.prefix_inc();
    'loop_: while ((first) != (last)) {
        'for_body: {
            if !(((*first) as i32) == ((*value) as i32)) {
                (*out) = (*first);
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub unsafe fn remove_116(
    mut first: *mut u32,
    mut last: *mut u32,
    value: LvalueRef<Const<u32>>,
) -> *mut u32 {
    let value = (value.as_ptr() as *const u32);
    'loop_: while ((first) != (last)) && (!((*first) == (*value))) {
        first.prefix_inc();
    }
    if ((first) == (last)) {
        return first;
    }
    let mut out: *mut u32 = first;
    first.prefix_inc();
    'loop_: while ((first) != (last)) {
        'for_body: {
            if !((*first) == (*value)) {
                (*out) = (*first);
                out.prefix_inc();
            }
        }
        first.prefix_inc();
    }
    return out;
}
pub unsafe fn reverse_109(mut first: *mut i32, mut last: *mut i32) {
    'loop_: while ((first) != (last)) {
        last.prefix_dec();
        if ((first) == (last)) {
            return;
        }
        iter_swap_118(first, last);
        first.prefix_inc();
    }
}
pub unsafe fn reverse_112(mut first: *mut u16, mut last: *mut u16) {
    'loop_: while ((first) != (last)) {
        last.prefix_dec();
        if ((first) == (last)) {
            return;
        }
        iter_swap_119(first, last);
        first.prefix_inc();
    }
}
pub unsafe fn reverse_115(mut first: *mut u32, mut last: *mut u32) {
    'loop_: while ((first) != (last)) {
        last.prefix_dec();
        if ((first) == (last)) {
            return;
        }
        iter_swap_120(first, last);
        first.prefix_inc();
    }
}
pub unsafe fn throwing___throw_length_error_79(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_76(mut what: *const libc::c_char) {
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
pub unsafe fn basic_string_construct_117(
    __return: *mut Vec<libc::c_char>,
    mut first: *mut i32,
    mut last: *mut i32,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while ((first) != (last)) {
        'for_body: {
            {
                let mut __tmp_104 = { ((*first) as libc::c_char) };
                (string).pop();
                (string).push((__tmp_104));
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace((&mut string), vec![0]));
    return;
}
pub unsafe fn char_traits_eq_77(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    return ((*a) == (*b));
}
pub unsafe fn char_traits_eq_88(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = (a.as_ptr() as *const u16);
    let b = (b.as_ptr() as *const u16);
    return (((*a) as i32) == ((*b) as i32));
}
pub unsafe fn char_traits_eq_98(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = (a.as_ptr() as *const u32);
    let b = (b.as_ptr() as *const u32);
    return ((*a) == (*b));
}
pub unsafe fn char_traits_lt_78(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    {
        return ((*a) < (*b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_89(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = (a.as_ptr() as *const u16);
    let b = (b.as_ptr() as *const u16);
    {
        return (((*a) as i32) < ((*b) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_lt_99(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = (a.as_ptr() as *const u32);
    let b = (b.as_ptr() as *const u32);
    {
        return ((*a) < (*b));
    }
    panic!("ub: non-void function does not return a value")
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_lt_4(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type IndirectionResult = LvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Const<Self>>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_3(__return, LvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_equal_to_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_4(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_4(__return, RvalueRef::bind(args )) ;
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
pub unsafe fn __cpp2rust_init_globals() {
    libcc2rs::LazyStatic::get(&raw mut npos_68);
    libcc2rs::LazyStatic::get(&raw mut npos_80);
    libcc2rs::LazyStatic::get(&raw mut npos_90);
}
