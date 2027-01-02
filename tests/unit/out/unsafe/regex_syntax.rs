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
pub unsafe fn __cpp2rust_copied_0(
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
pub unsafe fn __cpp2rust_replaces_allocator_1(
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
pub unsafe fn __cpp2rust_copy_allocator_2(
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
        mut first: *const i32,
        mut last: *const i32,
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_4: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_eq_5(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return (   ( ( * a ) . size_ ) == ( ( * b ) . size_ )   ) && (   ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 )   ) ;
}
pub unsafe fn operator_le_6(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return   ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) <= ( 0 )   ;
}
pub type anon_7 = usize;
pub const anon_7___local: anon_7 = 3;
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            temporary!(__tmp_0: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_0, __cpp2rust_copied_0 ( &raw mut __tmp_0 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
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
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: i32,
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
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
        return if ((*this).capacity_) > (anon_7___local as usize) {
            (*this).capacity_
        } else {
            anon_7___local as usize
        };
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
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, _b, _b_n,
            )
        };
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
                    if {
                        let _a: *const i32 = &(*a.offset((i) as isize));
                        let _b: *const i32 = &(*b.offset((i) as isize));
                        char_traits_lt_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*b.offset((i) as isize));
                        let _b: *const i32 = &(*a.offset((i) as isize));
                        char_traits_lt_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n) < (b_n) {
            -1_i32
        } else {
            if (a_n) > (b_n) { 1 } else { 0 }
        };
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
            throwing___throw_out_of_range_9(what);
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
                (0..checked_array_size_10((n).wrapping_add(1_usize)))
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
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { throwing___throw_length_error_11 ( c"basic_string::_M_create" .as_ptr() , ) ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_7___local as usize))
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
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   * first   , ) ;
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
                __cpp2rust_replaces_allocator_1(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                __cpp2rust_copy_allocator_2(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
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
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__new_block_39_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___ ( p , FalseType , ) );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__share_this_43_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___ ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pointer_: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__> {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___(
        mut p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std___cpp2rust_regex_automaton_std_regex_traits_char__>())
                > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___  = Box::leak(Box::new(<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ >::zero_init()));
                    std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_1(__p, p ) ;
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
    unsafe fn __share_42_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char____struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
    }
    unsafe fn __share_this_43_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char___(
        this: LvalueRef<Self>,
        mut p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::__share_42_struct_std___cpp2rust_regex_automaton_class_std_regex_traits_char____struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        {
            temporary!(__tmp_1: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_1, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(&raw mut __tmp_1, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        {
            temporary!(__tmp_2: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_2, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(&raw mut __tmp_2, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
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
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    pointer_: *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__> {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        return !(((*this).pointer_).is_null());
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        {
            temporary!(__tmp_3: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_3, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(&raw mut __tmp_3, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        {
            temporary!(__tmp_4: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_4, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(&raw mut __tmp_4, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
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
pub struct std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub __base: std___control_block,
    pointer_: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >(
            c"St15__pointer_blockISt26__cpp2rust_regex_automatonISt12regex_traitsIcEEE"
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
                __base
            )
                as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::dispose(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___control_block  , std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___, __base) as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___  ), )
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr()
                as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
    ) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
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
        _a0: LvalueRef<
            Const<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___;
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
pub unsafe fn make_shared_13(
    __return: *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
    args_0: RvalueRef<std_regex_constants_syntax_option_type>,
    args_1: LvalueRef<Const<std_regex_traits_char_>>,
) {
    let args_0 = args_0.as_ptr() as *mut std_regex_constants_syntax_option_type;
    let args_1 = args_1.as_ptr() as *const std_regex_traits_char_;
    let mut p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ = {
        let __p: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ = Box::leak(Box::new(
            <std___cpp2rust_regex_automaton_std_regex_traits_char__>::zero_init(),
        ));
        std___cpp2rust_regex_automaton_std_regex_traits_char__::constructor_1(
            __p,
            *args_0,
            LvalueRef::bind(args_1),
        );
        __p
    };
    std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_3_1(
        __return, p,
    );
    return;
}
pub unsafe fn operator_eq_14(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p =
        p.as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_eq_15(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr()
        as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_ne_16(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p =
        p.as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
    return std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    );
}
pub type std_regex_constants_syntax_option_type = u32;
pub const std_regex_constants_syntax_option_type___cpp2rust_icase:
    std_regex_constants_syntax_option_type = 1;
pub const std_regex_constants_syntax_option_type___cpp2rust_nosubs:
    std_regex_constants_syntax_option_type = 2;
pub const std_regex_constants_syntax_option_type___cpp2rust_optimize:
    std_regex_constants_syntax_option_type = 4;
pub const std_regex_constants_syntax_option_type___cpp2rust_collate:
    std_regex_constants_syntax_option_type = 8;
pub const std_regex_constants_syntax_option_type___cpp2rust_ECMAScript:
    std_regex_constants_syntax_option_type = 16;
pub const std_regex_constants_syntax_option_type___cpp2rust_basic:
    std_regex_constants_syntax_option_type = 32;
pub const std_regex_constants_syntax_option_type___cpp2rust_extended:
    std_regex_constants_syntax_option_type = 64;
pub const std_regex_constants_syntax_option_type___cpp2rust_awk:
    std_regex_constants_syntax_option_type = 128;
pub const std_regex_constants_syntax_option_type___cpp2rust_grep:
    std_regex_constants_syntax_option_type = 256;
pub const std_regex_constants_syntax_option_type___cpp2rust_egrep:
    std_regex_constants_syntax_option_type = 512;
pub const std_regex_constants_syntax_option_type___cpp2rust_polynomial:
    std_regex_constants_syntax_option_type = 1024;
pub const std_regex_constants_syntax_option_type___cpp2rust_multiline:
    std_regex_constants_syntax_option_type = 2048;
pub static mut icase_17: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_icase });
pub static mut nosubs_18: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_nosubs
    });
pub static mut collate_19: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_collate
    });
pub static mut ECMAScript_20: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_ECMAScript
    });
pub static mut basic_21: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_basic });
pub static mut extended_22: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_extended
    });
pub static mut awk_23: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_awk });
pub static mut grep_24: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_grep });
pub static mut egrep_25: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_egrep });
pub static mut multiline_26: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_multiline
    });
pub static mut __multiline_27: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_multiline
    });
pub static mut __polynomial_28: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_polynomial
    });
pub unsafe fn operator_bitand_29(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
}
pub unsafe fn operator_bitor_30(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_syntax_option_type;
}
pub type std_regex_constants_match_flag_type = u32;
pub const std_regex_constants_match_flag_type___cpp2rust_default:
    std_regex_constants_match_flag_type = 0;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bol:
    std_regex_constants_match_flag_type = 1;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eol:
    std_regex_constants_match_flag_type = 2;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bow:
    std_regex_constants_match_flag_type = 4;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eow:
    std_regex_constants_match_flag_type = 8;
pub const std_regex_constants_match_flag_type___cpp2rust_any: std_regex_constants_match_flag_type =
    16;
pub const std_regex_constants_match_flag_type___cpp2rust_not_null:
    std_regex_constants_match_flag_type = 32;
pub const std_regex_constants_match_flag_type___cpp2rust_continuous:
    std_regex_constants_match_flag_type = 64;
pub const std_regex_constants_match_flag_type___cpp2rust_prev_avail:
    std_regex_constants_match_flag_type = 128;
pub const std_regex_constants_match_flag_type___cpp2rust_sed: std_regex_constants_match_flag_type =
    256;
pub const std_regex_constants_match_flag_type___cpp2rust_no_copy:
    std_regex_constants_match_flag_type = 512;
pub const std_regex_constants_match_flag_type___cpp2rust_first_only:
    std_regex_constants_match_flag_type = 1024;
pub static mut match_default_31: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub static mut match_not_bol_32: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bol });
pub static mut match_not_eol_33: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eol });
pub static mut match_not_bow_34: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bow });
pub static mut match_not_eow_35: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eow });
pub static mut match_not_null_36: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_null });
pub static mut match_continuous_37: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_continuous
    });
pub static mut match_prev_avail_38: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_prev_avail
    });
pub static mut format_default_39: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub unsafe fn operator_bitand_40(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitor_41(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitnot_42(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitand_assign_43(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitand_40(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_6, __tmp_5) => {
                __tmp_5.write(__tmp_6);
                __tmp_5
            }
        },
    );
}
pub unsafe fn operator_bitor_assign_44(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitor_41(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_8, __tmp_7) => {
                __tmp_7.write(__tmp_8);
                __tmp_7
            }
        },
    );
}
pub type std_regex_constants_error_type = u32;
pub const std_regex_constants_error_type___cpp2rust_error_collate: std_regex_constants_error_type =
    0;
pub const std_regex_constants_error_type___cpp2rust_error_ctype: std_regex_constants_error_type = 1;
pub const std_regex_constants_error_type___cpp2rust_error_escape: std_regex_constants_error_type =
    2;
pub const std_regex_constants_error_type___cpp2rust_error_backref: std_regex_constants_error_type =
    3;
pub const std_regex_constants_error_type___cpp2rust_error_brack: std_regex_constants_error_type = 4;
pub const std_regex_constants_error_type___cpp2rust_error_paren: std_regex_constants_error_type = 5;
pub const std_regex_constants_error_type___cpp2rust_error_brace: std_regex_constants_error_type = 6;
pub const std_regex_constants_error_type___cpp2rust_error_badbrace: std_regex_constants_error_type =
    7;
pub const std_regex_constants_error_type___cpp2rust_error_range: std_regex_constants_error_type = 8;
pub const std_regex_constants_error_type___cpp2rust_error_space: std_regex_constants_error_type = 9;
pub const std_regex_constants_error_type___cpp2rust_error_badrepeat:
    std_regex_constants_error_type = 10;
pub const std_regex_constants_error_type___cpp2rust_error_complexity:
    std_regex_constants_error_type = 11;
pub const std_regex_constants_error_type___cpp2rust_error_stack: std_regex_constants_error_type =
    12;
pub const std_regex_constants_error_type___cpp2rust_error_null: std_regex_constants_error_type = 13;
pub const std_regex_constants_error_type___cpp2rust_error_grammar: std_regex_constants_error_type =
    14;
pub static mut error_collate_45: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_collate });
pub static mut error_ctype_46: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_ctype });
pub static mut error_escape_47: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_escape });
pub static mut error_backref_48: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_backref });
pub static mut error_brack_49: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_brack });
pub static mut error_paren_50: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_paren });
pub static mut error_brace_51: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_brace });
pub static mut error_badbrace_52: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_badbrace
    });
pub static mut error_range_53: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_range });
pub static mut error_space_54: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_space });
pub static mut error_badrepeat_55: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_badrepeat
    });
pub static mut error_complexity_56: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_complexity
    });
pub static mut error_stack_57: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_stack });
pub unsafe fn __cpp2rust_regex_message_58(
    mut code: std_regex_constants_error_type,
) -> *const libc::c_char {
    'switch: {
        match { code as i32 } {
            __v if __v == ((0 as std_regex_constants_error_type) as i32) => {
                return c"Invalid collating element in regular expression".as_ptr();
            }
            __v if __v == ((1 as std_regex_constants_error_type) as i32) => {
                return c"Invalid character class in regular expression".as_ptr();
            }
            __v if __v == ((2 as std_regex_constants_error_type) as i32) => {
                return c"Invalid escape in regular expression".as_ptr();
            }
            __v if __v == ((3 as std_regex_constants_error_type) as i32) => {
                return c"Invalid back reference in regular expression".as_ptr();
            }
            __v if __v == ((4 as std_regex_constants_error_type) as i32) => {
                return c"Mismatched \'[\' and \']\' in regular expression".as_ptr();
            }
            __v if __v == ((5 as std_regex_constants_error_type) as i32) => {
                return c"Mismatched \'(\' and \')\' in regular expression".as_ptr();
            }
            __v if __v == ((6 as std_regex_constants_error_type) as i32) => {
                return c"Mismatched \'{\' and \'}\' in regular expression".as_ptr();
            }
            __v if __v == ((7 as std_regex_constants_error_type) as i32) => {
                return c"Invalid range in \'{}\' in regular expression".as_ptr();
            }
            __v if __v == ((8 as std_regex_constants_error_type) as i32) => {
                return c"Invalid character range in regular expression".as_ptr();
            }
            __v if __v == ((9 as std_regex_constants_error_type) as i32) => {
                return c"Insufficient memory to compile regular expression".as_ptr();
            }
            __v if __v == ((10 as std_regex_constants_error_type) as i32) => {
                return c"Invalid \'?\', \'*\', or \'+\' in regular expression".as_ptr();
            }
            __v if __v == ((11 as std_regex_constants_error_type) as i32) => {
                return c"Complexity of regex match exceeded implementation limits".as_ptr();
            }
            __v if __v == ((12 as std_regex_constants_error_type) as i32) => {
                return c"Insufficient memory to determine regex match".as_ptr();
            }
            __v if __v == (std_regex_constants_error_type___cpp2rust_error_null as i32) => {
                return c"Unexpected null character in regular expression".as_ptr();
            }
            __v if __v == (std_regex_constants_error_type___cpp2rust_error_grammar as i32) => {
                return c"Conflicting regex grammar options".as_ptr();
            }
            _ => {
                return c"regex error".as_ptr();
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_error {
    pub __base: std_runtime_error,
    code_: std_regex_constants_error_type,
}
impl std_regex_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_regex_error>(c"St11regex_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_regex_error, __base.__base) as *mut std_regex_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_regex_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_regex_error, __base.__base) as *mut std_regex_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_regex_error, __base.__base) as *mut std_regex_error;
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
impl std_regex_error {
    unsafe fn delete_virtual(__p: *mut std_regex_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_regex_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_regex_error>) {
        let __p = this.as_ptr() as *mut std_regex_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_regex_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_regex_constants_error_type) {
        std_runtime_error::constructor_2(
            &raw mut (*this).__base,
            __cpp2rust_regex_message_58(code),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_regex_constants_error_type,
        mut what: *const libc::c_char,
    ) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> std_regex_constants_error_type {
        let this = this.as_ptr() as *const std_regex_error;
        return (*this).code_;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_regex_error>>) {
        let _a0 = _a0.as_ptr() as *const std_regex_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_regex_error>) {
        let _a0 = _a0.as_ptr() as *mut std_regex_error;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub static mut upper_59: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 1_u32 });
pub static mut lower_60: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 2_u32 });
pub static mut alpha_61: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 4_u32 });
pub static mut digit_62: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 8_u32 });
pub static mut xdigit_63: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 16_u32 });
pub static mut space_64: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 32_u32 });
pub static mut print_65: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 64_u32 });
pub static mut graph_66: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 128_u32 });
pub static mut cntrl_67: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 256_u32 });
pub static mut punct_68: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 512_u32 });
pub static mut alnum_69: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1024_u32 });
pub static mut blank_70: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 2048_u32 });
pub static mut underscore_71: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 4096_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_ctype {
    __empty: EmptyObject,
}
impl std___cpp2rust_regex_ctype {
    pub unsafe fn is_1(mut c: libc::c_char, mut mask: u32) -> bool {
        let u: i32 = (c as u8) as i32;
        return ((((mask) & (1 as u32)) != (0_u32)) && ((libcc2rs::ctype::isupper(u)) != (0)))
            || ((((mask) & (2 as u32)) != (0_u32)) && ((libcc2rs::ctype::islower(u)) != (0)))
            || ((((mask) & (4 as u32)) != (0_u32)) && ((libcc2rs::ctype::isalpha(u)) != (0)))
            || ((((mask) & (8 as u32)) != (0_u32)) && ((libcc2rs::ctype::isdigit(u)) != (0)))
            || ((((mask) & (16 as u32)) != (0_u32)) && ((libcc2rs::ctype::isxdigit(u)) != (0)))
            || ((((mask) & (32 as u32)) != (0_u32)) && ((libcc2rs::ctype::isspace(u)) != (0)))
            || ((((mask) & (64 as u32)) != (0_u32)) && ((libcc2rs::ctype::isprint(u)) != (0)))
            || ((((mask) & (128 as u32)) != (0_u32)) && ((libcc2rs::ctype::isgraph(u)) != (0)))
            || ((((mask) & (256 as u32)) != (0_u32)) && ((libcc2rs::ctype::iscntrl(u)) != (0)))
            || ((((mask) & (512 as u32)) != (0_u32)) && ((libcc2rs::ctype::ispunct(u)) != (0)))
            || ((((mask) & (1024 as u32)) != (0_u32)) && ((libcc2rs::ctype::isalnum(u)) != (0)))
            || ((((mask) & (2048 as u32)) != (0_u32)) && ((libcc2rs::ctype::isblank(u)) != (0)))
            || ((((mask) & (4096 as u32)) != (0_u32))
                && ((c as i32) == (('_' as libc::c_char) as i32)));
    }
    pub unsafe fn is_2(mut c: i32, mut mask: u32) -> bool {
        return ((c) >= (0))
            && ((c) < (128))
            && (std___cpp2rust_regex_ctype::is_1(c as libc::c_char, mask));
    }
    pub unsafe fn to_lower_3(mut c: libc::c_char) -> libc::c_char {
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as libc::c_char;
    }
    pub unsafe fn to_upper_4(mut c: libc::c_char) -> libc::c_char {
        return ({
            let mut __tmp_9 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_9)) {
                ((__tmp_9) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_9
            }
        }) as libc::c_char;
    }
    pub unsafe fn to_lower_5(mut c: i32) -> i32 {
        return if ((c) >= (0)) && ((c) < (128)) {
            std___cpp2rust_regex_ctype::to_lower_3(c as libc::c_char) as i32
        } else {
            c
        };
    }
    pub unsafe fn to_upper_6(mut c: i32) -> i32 {
        return if ((c) >= (0)) && ((c) < (128)) {
            std___cpp2rust_regex_ctype::to_upper_4(c as libc::c_char) as i32
        } else {
            c
        };
    }
    pub unsafe fn narrow_7(mut c: libc::c_char, mut _a1: libc::c_char) -> libc::c_char {
        return c;
    }
    pub unsafe fn narrow_8(mut c: i32, mut fallback: libc::c_char) -> libc::c_char {
        return if ((c) >= (0)) && ((c) < (128)) {
            c as libc::c_char
        } else {
            fallback
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_regex_traits_char_ {
    __empty: EmptyObject,
}
impl std_regex_traits_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn translate(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return c;
    }
    pub unsafe fn translate_nocase(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return std___cpp2rust_regex_ctype::to_lower_3(c);
    }
    pub unsafe fn isctype(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut mask: u32,
    ) -> bool {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return std___cpp2rust_regex_ctype::is_1(c, mask);
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>, mut c: libc::c_char, mut radix: i32) -> i32 {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut digit: i32 = -1_i32;
        if ((c as i32) >= (('0' as libc::c_char) as i32))
            && ((c as i32) <= (('9' as libc::c_char) as i32))
        {
            digit = (c as i32) - (('0' as libc::c_char) as i32);
        } else if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('f' as libc::c_char) as i32))
        {
            digit = ((c as i32) - (('a' as libc::c_char) as i32)) + (10);
        } else if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('F' as libc::c_char) as i32))
        {
            digit = ((c as i32) - (('A' as libc::c_char) as i32)) + (10);
        }
        return if (digit) < (radix) { digit } else { -1_i32 };
    }
    pub unsafe fn transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_regex_traits_char_;
        {
            temporary!(__tmp_10: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_10,
                    Constructor::construct(&raw mut __tmp_10, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct(&raw mut __tmp_11, ((last).bind_lvalue_const(),))
                );
                temporary!(__tmp_12 = CxxAllocator::zero_init());
                basic_string_construct_72(
                    __return,
                    ParameterObject::bind(&mut __tmp_10),
                    ParameterObject::bind(&mut __tmp_11),
                    LvalueRef::bind(&mut __tmp_12),
                )
            }
        };
        return;
    }
    pub unsafe fn transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut key: Vec<libc::c_char> = vec![0];
        let _dtor_key = DestroyGuard::new(&raw mut key);
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    let mut __tmp_13 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *const libc::c_char),
                        )
                    };
                    (key).pop();
                    (key).push(__tmp_13);
                    (key).push(0)
                };
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
        __return.write(std::mem::replace(&mut key, vec![0]));
        return;
    }
    pub unsafe fn transform_primary_6_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut key: Vec<libc::c_char> = vec![0];
        let _dtor_key = DestroyGuard::new(&raw mut key);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_14 = { std___cpp2rust_regex_ctype::to_lower_3(*first) };
                    (key).pop();
                    (key).push(__tmp_14);
                    (key).push(0)
                };
            }
            first.prefix_inc();
        }
        __return.write(std::mem::replace(&mut key, vec![0]));
        return;
    }
    pub unsafe fn lookup_collatename_7_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_15 =
                        { std___cpp2rust_regex_ctype::narrow_7(*first, '\0' as libc::c_char) };
                    (name).pop();
                    (name).push(__tmp_15);
                    (name).push(0)
                };
            }
            first.prefix_inc();
        }
        if (((name).len() - 1) == (1_usize))
            && (std___cpp2rust_regex_ctype::is_1(name[0_usize], 4 as u32))
        {
            __return.write(
                vec![name[0_usize] as libc::c_char; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            return;
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (65) {
                'for_body: {
                    if {
                        let mut __tmp_16 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_73))[(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_16,
                                (0..).take_while(|&i| *(__tmp_16).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        __return.write(
                            vec![i as libc::c_char; (1_usize) as usize]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (6) {
                'for_body: {
                    if {
                        let mut __tmp_17 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut more_names_74))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_17,
                                (0..).take_while(|&i| *(__tmp_17).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        __return.write(
                            vec![
                                ((('[' as libc::c_char) as i32) + (i)) as libc::c_char;
                                (1_usize) as usize
                            ]
                            .iter()
                            .cloned()
                            .chain(std::iter::once(0))
                            .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (5) {
                'for_body: {
                    if {
                        let mut __tmp_18 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut last_names_75))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_18,
                                (0..).take_while(|&i| *(__tmp_18).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        __return.write(
                            vec![
                                ((('{' as libc::c_char) as i32) + (i)) as libc::c_char;
                                (1_usize) as usize
                            ]
                            .iter()
                            .cloned()
                            .chain(std::iter::once(0))
                            .collect::<Vec<_>>(),
                        );
                        return;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(vec![0]);
        return;
    }
    pub unsafe fn lookup_classname_8_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        mut nocase: bool,
    ) -> u32 {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_19 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_7(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_19);
                    (name).push(0)
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (15) {
                'for_body: {
                    if {
                        let mut __tmp_20 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_76))[(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_20,
                                (0..).take_while(|&i| *(__tmp_20).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_77))
                            [(i) as usize];
                        if (nocase) && (((mask) == (2 as u32)) || ((mask) == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
impl Default for std_regex_traits_char_ {
    fn default() -> Self {
        unsafe {
            std_regex_traits_char_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_regex_traits_wchar_t_ {
    __empty: EmptyObject,
}
impl std_regex_traits_wchar_t_ {
    pub unsafe fn translate(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return c;
    }
    pub unsafe fn translate_nocase(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return std___cpp2rust_regex_ctype::to_lower_5(c);
    }
    pub unsafe fn isctype(this: LvalueRef<Const<Self>>, mut c: i32, mut mask: u32) -> bool {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return std___cpp2rust_regex_ctype::is_2(c, mask);
    }
    pub unsafe fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        {
            temporary!(__tmp_21: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__return, first , last , LvalueRef::bind(temporary!(__tmp_21 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn transform_primary_6_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        let key: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            __return
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_key = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * key ) ) , std___cpp2rust_regex_ctype::to_lower_5 (   * first   , ) , ) ;
            }
            first.prefix_inc();
        }
        _returned_key.release();
        return;
    }
    pub unsafe fn lookup_classname_8_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: *const i32,
        mut last: *const i32,
        mut nocase: bool,
    ) -> u32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_22 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_8(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_22);
                    (name).push(0)
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (15) {
                'for_body: {
                    if {
                        let mut __tmp_23 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_78))[(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_23,
                                (0..).take_while(|&i| *(__tmp_23).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_79))
                            [(i) as usize];
                        if (nocase) && (((mask) == (2 as u32)) || ((mask) == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
pub type std___cpp2rust_regex_opcode = i32;
pub const std___cpp2rust_regex_opcode_dummy: std___cpp2rust_regex_opcode = 0;
pub const std___cpp2rust_regex_opcode_alternative: std___cpp2rust_regex_opcode = 1;
pub const std___cpp2rust_regex_opcode_repeat: std___cpp2rust_regex_opcode = 2;
pub const std___cpp2rust_regex_opcode_backref: std___cpp2rust_regex_opcode = 3;
pub const std___cpp2rust_regex_opcode_line_begin: std___cpp2rust_regex_opcode = 4;
pub const std___cpp2rust_regex_opcode_line_end: std___cpp2rust_regex_opcode = 5;
pub const std___cpp2rust_regex_opcode_word_boundary: std___cpp2rust_regex_opcode = 6;
pub const std___cpp2rust_regex_opcode_lookahead: std___cpp2rust_regex_opcode = 7;
pub const std___cpp2rust_regex_opcode_subexpr_begin: std___cpp2rust_regex_opcode = 8;
pub const std___cpp2rust_regex_opcode_subexpr_end: std___cpp2rust_regex_opcode = 9;
pub const std___cpp2rust_regex_opcode_match: std___cpp2rust_regex_opcode = 10;
pub const std___cpp2rust_regex_opcode_accept: std___cpp2rust_regex_opcode = 11;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_state {
    pub opcode: std___cpp2rust_regex_opcode,
    pub next: i64,
    pub alt: i64,
    pub index: usize,
    pub negated: bool,
}
impl std___cpp2rust_regex_state {
    pub unsafe fn has_alt(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_state;
        return (((*this).opcode) == (std___cpp2rust_regex_opcode_alternative))
            || (((*this).opcode) == (std___cpp2rust_regex_opcode_repeat))
            || (((*this).opcode) == (std___cpp2rust_regex_opcode_lookahead));
    }
}
pub type std___cpp2rust_regex_matcher_kind = i32;
pub const std___cpp2rust_regex_matcher_kind_character: std___cpp2rust_regex_matcher_kind = 0;
pub const std___cpp2rust_regex_matcher_kind_any_ecma: std___cpp2rust_regex_matcher_kind = 1;
pub const std___cpp2rust_regex_matcher_kind_any_posix: std___cpp2rust_regex_matcher_kind = 2;
pub const std___cpp2rust_regex_matcher_kind_bracket: std___cpp2rust_regex_matcher_kind = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    pub kind: std___cpp2rust_regex_matcher_kind,
    pub flags: std_regex_constants_syntax_option_type,
    pub character: libc::c_char,
    pub negated: bool,
    pub characters: CxxVector<libc::c_char>,
    pub range_firsts: CxxVector<libc::c_char>,
    pub range_lasts: CxxVector<libc::c_char>,
    pub equivalences: CxxVector<Vec<libc::c_char>>,
    pub classes: u32,
    pub negated_classes: CxxVector<u32>,
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut kind: std___cpp2rust_regex_matcher_kind,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        (&raw mut (*this).kind).write(kind);
        (&raw mut (*this).flags).write(flags);
        (&raw mut (*this).character).write(0 as libc::c_char);
        (&raw mut (*this).negated).write(false);
        Constructor::construct(&raw mut (*this).characters, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).characters));
            }
        });
        Constructor::construct(&raw mut (*this).range_firsts, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_firsts));
            }
        });
        Constructor::construct(&raw mut (*this).range_lasts, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_lasts));
            }
        });
        Constructor::construct(&raw mut (*this).equivalences, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).equivalences));
            }
        });
        (&raw mut (*this).classes).write(0_u32);
        Constructor::construct(&raw mut (*this).negated_classes, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).negated_classes,
                ));
            }
        });
        Constructor::construct(&raw mut (*this).cache, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cache));
            }
        });
    }
    pub unsafe fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_char_::translate_nocase(
                LvalueRef::bind(&raw const (*traits)),
                c,
            );
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_char_::translate(LvalueRef::bind(&raw const (*traits)), c);
        }
        return c;
    }
    pub unsafe fn add_collating_element(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
        symbol: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let symbol = symbol.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*symbol) = std::mem::replace(
                    &mut (*(temporary!(__tmp_24, {
                        let _first: *const libc::c_char = (*name).as_ptr();
                        let _last: *const libc::c_char =
                            (*name).as_ptr().offset(((*name).len() - 1) as isize);
                        std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                            LvalueRef::bind(&raw const (*traits)),
                            &raw mut __tmp_24,
                            _first,
                            _last,
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (*symbol).len() <= 1 {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        0 as std_regex_constants_error_type,
                        c"Invalid collate element.".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        CxxVector::push_back(
            (&mut (*this).characters).bind_lvalue(),
            std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind((this).cast_const()),
                (&mut (*symbol))[0_usize],
                LvalueRef::bind(traits),
            ),
        );
    }
    pub unsafe fn add_equivalence_class(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        object!(symbol, Vec<libc::c_char>, |symbol| ({
            let _first: *const libc::c_char = (*name).as_ptr();
            let _last: *const libc::c_char = (*name).as_ptr().offset(((*name).len() - 1) as isize);
            std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                LvalueRef::bind(&raw const (*traits)),
                symbol,
                _first,
                _last,
            )
        }));
        if (symbol).len() <= 1 {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        0 as std_regex_constants_error_type,
                        c"Invalid equivalence class.".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).equivalences).bind_lvalue(),
                (temporary!(__tmp_25, {
                    let _first: *const libc::c_char = (symbol).as_ptr();
                    let _last: *const libc::c_char =
                        (symbol).as_ptr().offset(((symbol).len() - 1) as isize);
                    std_regex_traits_char_::transform_primary_6_const_char_ptr(
                        LvalueRef::bind(&raw const (*traits)),
                        &raw mut __tmp_25,
                        _first,
                        _last,
                    )
                }))
                .bind_rvalue(),
            )
        };
    }
    pub unsafe fn add_class(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
        mut negate: bool,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let mask: u32 = {
            let __object = &raw const (*traits);
            let _first: *const libc::c_char = (*name).as_ptr();
            let _last: *const libc::c_char = (*name).as_ptr().offset(((*name).len() - 1) as isize);
            std_regex_traits_char_::lookup_classname_8_const_char_ptr(
                LvalueRef::bind(__object),
                _first,
                _last,
                (({
                    let _a: std_regex_constants_syntax_option_type = (*this).flags;
                    operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
                }) as u32)
                    != (0_u32),
            )
        };
        if (mask) == (0_u32) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        0 as std_regex_constants_error_type,
                        c"Invalid character class.".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        if negate {
            CxxVector::push_back((&mut (*this).negated_classes).bind_lvalue(), mask);
        } else {
            (*this).classes |= mask;
        }
    }
    pub unsafe fn add_range(
        this: LvalueRef<Self>,
        mut first: libc::c_char,
        mut last: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        if (first as i32) > (last as i32) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        8 as std_regex_constants_error_type,
                        c"Invalid range in bracket expression.".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        CxxVector::push_back((&mut (*this).range_firsts).bind_lvalue(), first);
        CxxVector::push_back((&mut (*this).range_lasts).bind_lvalue(), last);
    }
    pub unsafe fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let first: libc::c_char = *((*this).range_firsts).element(i);
        let last: libc::c_char = *((*this).range_lasts).element(i);
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let lower: libc::c_char = std___cpp2rust_regex_ctype::to_lower_3(c);
            let upper: libc::c_char = std___cpp2rust_regex_ctype::to_upper_4(c);
            return (((first as i32) <= (lower as i32)) && ((lower as i32) <= (last as i32)))
                || (((first as i32) <= (upper as i32)) && ((upper as i32) <= (last as i32)));
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let mut from: Vec<libc::c_char> = vec![first; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_from = DestroyGuard::new(&raw mut from);
            let mut to: Vec<libc::c_char> = vec![last; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_to = DestroyGuard::new(&raw mut to);
            let mut text: Vec<libc::c_char> = vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_text = DestroyGuard::new(&raw mut text);
            object!(key, Vec<libc::c_char>, |key| {
                temporary!(__tmp_26: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_27: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_26 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_27 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_26) , ParameterObject::bind(& mut __tmp_27) , )
                }
            });
            return {
                temporary!(__tmp_29: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_30: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_32: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_33: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( ( *temporary!(__tmp_28,   { temporary!(__tmp_29 = RandomAccessIterator::Vec((from ).as_ptr().cast_mut()) ); temporary!(__tmp_30 = RandomAccessIterator::Vec((from ).as_ptr().add((from ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_28 , ParameterObject::bind(& mut __tmp_29) , ParameterObject::bind(& mut __tmp_30) , ) }   )   ).compare_chars((key ).chars()).is_le() ) && ( (key ).compare_chars(( *temporary!(__tmp_31,   { temporary!(__tmp_32 = RandomAccessIterator::Vec((to ).as_ptr().cast_mut()) ); temporary!(__tmp_33 = RandomAccessIterator::Vec((to ).as_ptr().add((to ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_31 , ParameterObject::bind(& mut __tmp_32) , ParameterObject::bind(& mut __tmp_33) , ) }   )   ).chars()).is_le() )
            };
        }
        return ((first as i32) <= (c as i32)) && ((c as i32) <= (last as i32));
    }
    pub unsafe fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let translated: libc::c_char =
            std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).characters).size()) {
                'for_body: {
                    if ((*((*this).characters).element(i)) as i32) == (translated as i32) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).range_firsts).size()) {
                'for_body: {
                    if std___cpp2rust_regex_matcher_std_regex_traits_char__::in_range(
                        LvalueRef::bind(this),
                        i,
                        c,
                        LvalueRef::bind(traits),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if std_regex_traits_char_::isctype(
            LvalueRef::bind(&raw const (*traits)),
            c,
            (*this).classes,
        ) {
            return true;
        }
        if !(((*this).equivalences).empty()) {
            let mut text: Vec<libc::c_char> = vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_text = DestroyGuard::new(&raw mut text);
            object!(key, Vec<libc::c_char>, |key| {
                temporary!(__tmp_34: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_35: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_34 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_35 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_34) , ParameterObject::bind(& mut __tmp_35) , )
                }
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).equivalences).size()) {
                    'for_body: {
                        if (&(*((*this).equivalences).element(i))) == (&key) {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).negated_classes).size()) {
                'for_body: {
                    if !(std_regex_traits_char_::isctype(
                        LvalueRef::bind(&raw const (*traits)),
                        c,
                        *((*this).negated_classes).element(i),
                    )) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn fill_cache(
        this: LvalueRef<Self>,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        {
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (256) {
                    'for_body: {
                        CxxVector::push_back(
                            (&mut (*this).cache).bind_lvalue(),
                            (std___cpp2rust_regex_matcher_std_regex_traits_char__::in_bracket(
                                LvalueRef::bind((this).cast_const()),
                                i as libc::c_char,
                                LvalueRef::bind(traits),
                            ) as i32)
                                != ((*this).negated as i32),
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
    }
    pub unsafe fn ends_line_10(mut c: libc::c_char) -> bool {
        return ((c as i32) == (('\n' as libc::c_char) as i32))
            || ((c as i32) == (('\r' as libc::c_char) as i32));
    }
    pub unsafe fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_character) {
            return (std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            ) as i32)
                == ((*this).character as i32);
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_ecma) {
            return !(std___cpp2rust_regex_matcher_std_regex_traits_char__::ends_line_10(c));
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_posix) {
            return (c as i32) != ((0 as libc::c_char) as i32);
        }
        if !(((*this).cache).empty()) {
            return (*((*this).cache).element((c as u8) as usize)) as bool;
        }
        return (std___cpp2rust_regex_matcher_std_regex_traits_char__::in_bracket(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        ) as i32)
            != ((*this).negated as i32);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&mut (*_a0).characters).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).characters));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_firsts));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_lasts));
            }
        });
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).equivalences));
            }
        });
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).negated_classes,
                ));
            }
        });
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cache));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    pub kind: std___cpp2rust_regex_matcher_kind,
    pub flags: std_regex_constants_syntax_option_type,
    pub character: i32,
    pub negated: bool,
    pub characters: CxxVector<i32>,
    pub range_firsts: CxxVector<i32>,
    pub range_lasts: CxxVector<i32>,
    pub equivalences:
        CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    pub classes: u32,
    pub negated_classes: CxxVector<u32>,
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    pub unsafe fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_wchar_t_::translate_nocase(
                LvalueRef::bind(&raw const (*traits)),
                c,
            );
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_wchar_t_::translate(LvalueRef::bind(&raw const (*traits)), c);
        }
        return c;
    }
    pub unsafe fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        let first: i32 = *((*this).range_firsts).element(i);
        let last: i32 = *((*this).range_lasts).element(i);
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let lower: i32 = std___cpp2rust_regex_ctype::to_lower_5(c);
            let upper: i32 = std___cpp2rust_regex_ctype::to_upper_6(c);
            return (((first) <= (lower)) && ((lower) <= (last)))
                || (((first) <= (upper)) && ((upper) <= (last)));
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_29(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            object!(
                from,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |from| {
                    temporary!(__tmp_36: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from, 1_usize , first , LvalueRef::bind(temporary!(__tmp_36 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_37: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to, 1_usize , last , LvalueRef::bind(temporary!(__tmp_37 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_38: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_38 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    let __object = &raw const (*traits);
                    let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const text ) , ) ;
                    let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const text ) , ) ;
                    std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                        LvalueRef::bind(__object),
                        key,
                        _first,
                        _last,
                    )
                })
            );
            return {
                temporary!(__tmp_39: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                temporary!(__tmp_40: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_39, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const from ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const from ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_39,
                            _first,
                            _last,
                        )
                    });
                    operator_le_6(LvalueRef::bind(&mut __tmp_39), LvalueRef::bind(&key))
                }) && ({
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & key ;
                    temporary!(__tmp_40, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const to ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const to ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_40,
                            _first,
                            _last,
                        )
                    });
                    operator_le_6(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_40))
                })
            };
        }
        return ((first) <= (c)) && ((c) <= (last));
    }
    pub unsafe fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        let translated: i32 = std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).characters).size()) {
                'for_body: {
                    if ((*((*this).characters).element(i)) as i32) == (translated) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).range_firsts).size()) {
                'for_body: {
                    if std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_range(
                        LvalueRef::bind(this),
                        i,
                        c,
                        LvalueRef::bind(traits),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if std_regex_traits_wchar_t_::isctype(
            LvalueRef::bind(&raw const (*traits)),
            c,
            (*this).classes,
        ) {
            return true;
        }
        if !(((*this).equivalences).empty()) {
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_41: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_41 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    let __object = &raw const (*traits);
                    let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const text ) , ) ;
                    let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const text ) , ) ;
                    std_regex_traits_wchar_t_::transform_primary_6_const_wchar_t_ptr(
                        LvalueRef::bind(__object),
                        key,
                        _first,
                        _last,
                    )
                })
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).equivalences).size()) {
                    'for_body: {
                        if {
                            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & (*(( * this ) . equivalences ).element( i  )) ;
                            operator_eq_5(LvalueRef::bind(_a), LvalueRef::bind(&key))
                        } {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).negated_classes).size()) {
                'for_body: {
                    if !(std_regex_traits_wchar_t_::isctype(
                        LvalueRef::bind(&raw const (*traits)),
                        c,
                        *((*this).negated_classes).element(i),
                    )) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn ends_line_11(mut c: i32) -> bool {
        return ((c) == (10 as i32)) || ((c) == (13 as i32)) || ((c) == (8232)) || ((c) == (8233));
    }
    pub unsafe fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_character) {
            return (std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            )) == ((*this).character);
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_ecma) {
            return !(std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::ends_line_11(c));
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_posix) {
            return (c) != (0_i32);
        }
        if !(((*this).cache).empty()) {
            return (*((*this).cache).element((c as u8) as usize)) as bool;
        }
        return (std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_bracket(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        ) as i32)
            != ((*this).negated as i32);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&(*_a0).characters).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).characters));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&(*_a0).range_firsts).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_firsts));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&(*_a0).range_lasts).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_lasts));
            }
        });
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&(*_a0).equivalences).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).equivalences));
            }
        });
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&(*_a0).negated_classes).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).negated_classes,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).cache,
            ((&(*_a0).cache).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cache));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&mut (*_a0).characters).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).characters));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_firsts));
            }
        });
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).range_lasts));
            }
        });
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).equivalences));
            }
        });
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).negated_classes,
                ));
            }
        });
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).cache));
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
pub struct std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    pub flags: std_regex_constants_syntax_option_type,
    pub subexpressions: usize,
    pub states: CxxVector<std___cpp2rust_regex_state>,
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    pub traits: std_regex_traits_char_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut flags: std_regex_constants_syntax_option_type,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        (&raw mut (*this).flags).write(flags);
        (&raw mut (*this).subexpressions).write(0_usize);
        Constructor::construct(&raw mut (*this).states, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).states));
            }
        });
        Constructor::construct(&raw mut (*this).matchers, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matchers));
            }
        });
        (&raw mut (*this).traits).write(*traits);
    }
    pub unsafe fn insert(
        this: LvalueRef<Self>,
        mut opcode: std___cpp2rust_regex_opcode,
        mut next: i64,
        mut alt: i64,
        mut index: usize,
        mut negated: bool,
    ) -> i64 {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__;
        let mut state: std___cpp2rust_regex_state = <std___cpp2rust_regex_state>::default();
        state.opcode = opcode;
        state.next = next;
        state.alt = alt;
        state.index = index;
        state.negated = negated;
        return std___cpp2rust_regex_automaton_std_regex_traits_char__::insert_state(
            LvalueRef::bind(this),
            LvalueRef::bind(&state),
        );
    }
    pub unsafe fn insert_state(
        this: LvalueRef<Self>,
        state: LvalueRef<Const<std___cpp2rust_regex_state>>,
    ) -> i64 {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__;
        let state = state.as_ptr() as *const std___cpp2rust_regex_state;
        CxxVector::push_back((&mut (*this).states).bind_lvalue(), *state);
        if (((*this).states).size()) > (100000_usize) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(__p,  9 as std_regex_constants_error_type   , c"Number of NFA states exceeds limit. Please use shorter regex string, or use smaller brace expression, or make _GLIBCXX_REGEX_STATE_LIMIT larger." .as_ptr() ) ;
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return ((((*this).states).size()) as i64) - (1_i64);
    }
    pub unsafe fn skip_dummies(this: LvalueRef<Const<Self>>, mut id: i64) -> i64 {
        let this = this.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__;
        'loop_: while ((id) >= (0_i64))
            && (((*((*this).states).element(id as usize)).opcode)
                == (std___cpp2rust_regex_opcode_dummy))
        {
            id = (*((*this).states).element(id as usize)).next;
        }
        return id;
    }
    pub unsafe fn eliminate_dummies(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).states).size()) {
                'for_body: {
                    (*((*this).states).element(i)).next = {
                        let __object = (this).cast_const();
                        let _id: i64 = (*((*this).states).element(i)).next;
                        std___cpp2rust_regex_automaton_std_regex_traits_char__::skip_dummies(
                            LvalueRef::bind(__object),
                            _id,
                        )
                    };
                    if std___cpp2rust_regex_state::has_alt(LvalueRef::bind(
                        &raw const (*((*this).states).element(i)),
                    )) {
                        (*((*this).states).element(i)).alt = {
                            let __object = (this).cast_const();
                            let _id: i64 = (*((*this).states).element(i)).alt;
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::skip_dummies(
                                LvalueRef::bind(__object),
                                _id,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&mut (*_a0).states).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).states));
            }
        });
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matchers));
            }
        });
        (&raw mut (*this).traits).write((*_a0).traits);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    pub flags: std_regex_constants_syntax_option_type,
    pub subexpressions: usize,
    pub states: CxxVector<std___cpp2rust_regex_state>,
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    pub traits: std_regex_traits_wchar_t_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&(*_a0).states).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).states));
            }
        });
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&(*_a0).matchers).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matchers));
            }
        });
        (&raw mut (*this).traits).write((*_a0).traits);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&mut (*_a0).states).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).states));
            }
        });
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matchers));
            }
        });
        (&raw mut (*this).traits).write((*_a0).traits);
    }
}
pub type std___cpp2rust_regex_token = i32;
pub const std___cpp2rust_regex_token_anychar: std___cpp2rust_regex_token = 0;
pub const std___cpp2rust_regex_token_ord_char: std___cpp2rust_regex_token = 1;
pub const std___cpp2rust_regex_token_oct_num: std___cpp2rust_regex_token = 2;
pub const std___cpp2rust_regex_token_hex_num: std___cpp2rust_regex_token = 3;
pub const std___cpp2rust_regex_token_backref: std___cpp2rust_regex_token = 4;
pub const std___cpp2rust_regex_token_subexpr_begin: std___cpp2rust_regex_token = 5;
pub const std___cpp2rust_regex_token_subexpr_no_group_begin: std___cpp2rust_regex_token = 6;
pub const std___cpp2rust_regex_token_subexpr_lookahead_begin: std___cpp2rust_regex_token = 7;
pub const std___cpp2rust_regex_token_subexpr_end: std___cpp2rust_regex_token = 8;
pub const std___cpp2rust_regex_token_bracket_begin: std___cpp2rust_regex_token = 9;
pub const std___cpp2rust_regex_token_bracket_neg_begin: std___cpp2rust_regex_token = 10;
pub const std___cpp2rust_regex_token_bracket_end: std___cpp2rust_regex_token = 11;
pub const std___cpp2rust_regex_token_interval_begin: std___cpp2rust_regex_token = 12;
pub const std___cpp2rust_regex_token_interval_end: std___cpp2rust_regex_token = 13;
pub const std___cpp2rust_regex_token_quoted_class: std___cpp2rust_regex_token = 14;
pub const std___cpp2rust_regex_token_char_class_name: std___cpp2rust_regex_token = 15;
pub const std___cpp2rust_regex_token_collsymbol: std___cpp2rust_regex_token = 16;
pub const std___cpp2rust_regex_token_equiv_class_name: std___cpp2rust_regex_token = 17;
pub const std___cpp2rust_regex_token_opt: std___cpp2rust_regex_token = 18;
pub const std___cpp2rust_regex_token_or_: std___cpp2rust_regex_token = 19;
pub const std___cpp2rust_regex_token_closure0: std___cpp2rust_regex_token = 20;
pub const std___cpp2rust_regex_token_closure1: std___cpp2rust_regex_token = 21;
pub const std___cpp2rust_regex_token_line_begin: std___cpp2rust_regex_token = 22;
pub const std___cpp2rust_regex_token_line_end: std___cpp2rust_regex_token = 23;
pub const std___cpp2rust_regex_token_word_bound: std___cpp2rust_regex_token = 24;
pub const std___cpp2rust_regex_token_comma: std___cpp2rust_regex_token = 25;
pub const std___cpp2rust_regex_token_dup_count: std___cpp2rust_regex_token = 26;
pub const std___cpp2rust_regex_token_eof: std___cpp2rust_regex_token = 27;
pub const std___cpp2rust_regex_token_bracket_dash: std___cpp2rust_regex_token = 28;
pub type std___cpp2rust_regex_scanner_char__state = i32;
pub const std___cpp2rust_regex_scanner_char__state_normal:
    std___cpp2rust_regex_scanner_char__state = 0;
pub const std___cpp2rust_regex_scanner_char__state_in_brace:
    std___cpp2rust_regex_scanner_char__state = 1;
pub const std___cpp2rust_regex_scanner_char__state_in_bracket:
    std___cpp2rust_regex_scanner_char__state = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_scanner_char_ {
    pub token: std___cpp2rust_regex_token,
    pub value: Vec<libc::c_char>,
    text_: Vec<libc::c_char>,
    position_: usize,
    flags_: std_regex_constants_syntax_option_type,
    special_: Vec<libc::c_char>,
    state_: std___cpp2rust_regex_scanner_char__state,
    at_bracket_start_: bool,
}
impl std___cpp2rust_regex_scanner_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).token).write(std___cpp2rust_regex_token_eof);
        (&raw mut (*this).value).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
        (&raw mut (*this).text_).write((*text).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).position_).write(0_usize);
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).special_).write({
            let mut __tmp_42 = { std___cpp2rust_regex_scanner_char_::special_characters(flags) };
            std::slice::from_raw_parts(
                __tmp_42,
                (0..).take_while(|&i| *(__tmp_42).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).special_));
            }
        });
        (&raw mut (*this).state_).write(std___cpp2rust_regex_scanner_char__state_normal);
        (&raw mut (*this).at_bracket_start_).write(false);
        std___cpp2rust_regex_scanner_char_::advance(LvalueRef::bind(this));
    }
    pub unsafe fn advance(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
            (*this).token = std___cpp2rust_regex_token_eof;
        } else if ((*this).state_) == (std___cpp2rust_regex_scanner_char__state_normal) {
            std___cpp2rust_regex_scanner_char_::scan_normal(LvalueRef::bind(this));
        } else if ((*this).state_) == (std___cpp2rust_regex_scanner_char__state_in_bracket) {
            std___cpp2rust_regex_scanner_char_::scan_in_bracket(LvalueRef::bind(this));
        } else {
            std___cpp2rust_regex_scanner_char_::scan_in_brace(LvalueRef::bind(this));
        }
    }
    unsafe fn special_characters(
        mut flags: std_regex_constants_syntax_option_type,
    ) -> *const libc::c_char {
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c"^$\\.*+?()[]{}|".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_29(_a, 32 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c".[\\*^$".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_29(_a, 256 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c".[\\*^$\n".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_29(_a, 512 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c".[\\()*+?{|^$\n".as_ptr();
        }
        return c".[\\()*+?{|^$".as_ptr();
    }
    unsafe fn is_ecma(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
    }
    unsafe fn is_basic(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, {
                let _a: std_regex_constants_syntax_option_type =
                    32 as std_regex_constants_syntax_option_type;
                operator_bitor_30(_a, 256 as std_regex_constants_syntax_option_type)
            })
        }) as u32)
            != (0_u32);
    }
    unsafe fn is_awk(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 128 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
    }
    unsafe fn at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return ((*this).position_) == (((*this).text_).len() - 1);
    }
    unsafe fn next_is(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (!(std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this))))
            && (((&(*this)).text_[(*this).position_] as i32) == ((c as libc::c_char) as i32));
    }
    unsafe fn next_is_digit(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (!(std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(this))))
            && (std___cpp2rust_regex_ctype::is_1((&(*this)).text_[(*this).position_], 8 as u32));
    }
    unsafe fn set(this: LvalueRef<Self>, mut t: std___cpp2rust_regex_token, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        (*this).token = t;
        basic_string_assign_80(LvalueRef::bind(&mut (*this).value), 1_usize, c);
    }
    unsafe fn scan_normal(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let mut c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        let narrow: libc::c_char = std___cpp2rust_regex_ctype::narrow_7(c, ' ' as libc::c_char);
        if ((narrow as i32) != (('\0' as libc::c_char) as i32))
            && ((((*this).special_).find_chars(&[narrow], 0_usize)) == (usize::MAX))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
            return;
        }
        if (c as i32) == (('\\' as libc::c_char) as i32) {
            if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_2(
                            __p,
                            2 as std_regex_constants_error_type,
                            c"Invalid escape at end of regular expression".as_ptr(),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            if (!(std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind(
                (this).cast_const(),
            )))) || ((!(std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '(' as libc::c_char,
            ))) && (!(std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                ')' as libc::c_char,
            ))) && (!(std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '{' as libc::c_char,
            )))) {
                std___cpp2rust_regex_scanner_char_::eat_escape(LvalueRef::bind(this));
                return;
            }
            c = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        }
        if (c as i32) == (('(' as libc::c_char) as i32) {
            std___cpp2rust_regex_scanner_char_::scan_parenthesis(LvalueRef::bind(this));
        } else if (c as i32) == ((')' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_subexpr_end;
        } else if (c as i32) == (('[' as libc::c_char) as i32) {
            (*this).state_ = std___cpp2rust_regex_scanner_char__state_in_bracket;
            (*this).at_bracket_start_ = true;
            if std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '^' as libc::c_char,
            ) {
                (*this).token = std___cpp2rust_regex_token_bracket_neg_begin;
                (*this).position_.prefix_inc();
            } else {
                (*this).token = std___cpp2rust_regex_token_bracket_begin;
            }
        } else if (c as i32) == (('{' as libc::c_char) as i32) {
            (*this).state_ = std___cpp2rust_regex_scanner_char__state_in_brace;
            (*this).token = std___cpp2rust_regex_token_interval_begin;
        } else if (c as i32) == ((0 as libc::c_char) as i32) {
            if !(std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind((this).cast_const())))
            {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_1(
                            __p,
                            std_regex_constants_error_type___cpp2rust_error_null,
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        } else if (c as i32) == (('^' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_line_begin;
        } else if (c as i32) == (('$' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_line_end;
        } else if (c as i32) == (('.' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_anychar;
        } else if (c as i32) == (('*' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_closure0;
        } else if (c as i32) == (('+' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_closure1;
        } else if (c as i32) == (('?' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_opt;
        } else if ((c as i32) == (('|' as libc::c_char) as i32))
            || ((c as i32) == (('\n' as libc::c_char) as i32))
        {
            (*this).token = std___cpp2rust_regex_token_or_;
        } else {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        }
    }
    unsafe fn scan_parenthesis(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        if (std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind((this).cast_const())))
            && (std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '?' as libc::c_char,
            ))
        {
            (*this).position_.prefix_inc();
            if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_1(__p, 5 as std_regex_constants_error_type);
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            let c: libc::c_char = (&mut (*this)).text_[(*this).position_];
            if (c as i32) == ((':' as libc::c_char) as i32) {
                (*this).token = std___cpp2rust_regex_token_subexpr_no_group_begin;
            } else if (c as i32) == (('=' as libc::c_char) as i32) {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this),
                    std___cpp2rust_regex_token_subexpr_lookahead_begin,
                    ('p' as libc::c_char) as libc::c_char,
                );
            } else if (c as i32) == (('!' as libc::c_char) as i32) {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this),
                    std___cpp2rust_regex_token_subexpr_lookahead_begin,
                    ('n' as libc::c_char) as libc::c_char,
                );
            } else {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_2(
                            __p,
                            5 as std_regex_constants_error_type,
                            c"Invalid \'(?...)\' zero-width assertion in regular expression"
                                .as_ptr(),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            (*this).position_.prefix_inc();
        } else if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 2 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            (*this).token = std___cpp2rust_regex_token_subexpr_no_group_begin;
        } else {
            (*this).token = std___cpp2rust_regex_token_subexpr_begin;
        }
    }
    unsafe fn scan_in_bracket(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        if (c as i32) == (('-' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_bracket_dash;
        } else if (c as i32) == (('[' as libc::c_char) as i32) {
            if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_2(
                            __p,
                            4 as std_regex_constants_error_type,
                            c"Incomplete \'[[\' character class in regular expression".as_ptr(),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            if std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '.' as libc::c_char,
            ) {
                (*this).token = std___cpp2rust_regex_token_collsymbol;
                std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this));
            } else if std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                ':' as libc::c_char,
            ) {
                (*this).token = std___cpp2rust_regex_token_char_class_name;
                std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this));
            } else if std___cpp2rust_regex_scanner_char_::next_is(
                LvalueRef::bind((this).cast_const()),
                '=' as libc::c_char,
            ) {
                (*this).token = std___cpp2rust_regex_token_equiv_class_name;
                std___cpp2rust_regex_scanner_char_::eat_class(LvalueRef::bind(this));
            } else {
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this),
                    std___cpp2rust_regex_token_ord_char,
                    c,
                );
            }
        } else if ((c as i32) == ((']' as libc::c_char) as i32))
            && ((std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind((this).cast_const())))
                || (!((*this).at_bracket_start_)))
        {
            (*this).token = std___cpp2rust_regex_token_bracket_end;
            (*this).state_ = std___cpp2rust_regex_scanner_char__state_normal;
        } else if ((c as i32) == (('\\' as libc::c_char) as i32))
            && ((std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind((this).cast_const())))
                || (std___cpp2rust_regex_scanner_char_::is_awk(LvalueRef::bind(
                    (this).cast_const(),
                ))))
        {
            std___cpp2rust_regex_scanner_char_::eat_escape(LvalueRef::bind(this));
        } else {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        }
        (*this).at_bracket_start_ = false;
    }
    unsafe fn scan_in_brace(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        if std___cpp2rust_regex_ctype::is_1(c, 8 as u32) {
            std___cpp2rust_regex_scanner_char_::eat_digits(LvalueRef::bind(this), c);
            (*this).token = std___cpp2rust_regex_token_dup_count;
        } else if (c as i32) == ((',' as libc::c_char) as i32) {
            (*this).token = std___cpp2rust_regex_token_comma;
        } else if std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind((this).cast_const()))
        {
            if ((c as i32) != (('\\' as libc::c_char) as i32))
                || (!(std___cpp2rust_regex_scanner_char_::next_is(
                    LvalueRef::bind((this).cast_const()),
                    '}' as libc::c_char,
                )))
            {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_1(__p, 7 as std_regex_constants_error_type);
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            (*this).state_ = std___cpp2rust_regex_scanner_char__state_normal;
            (*this).token = std___cpp2rust_regex_token_interval_end;
            (*this).position_.prefix_inc();
        } else if (c as i32) == (('}' as libc::c_char) as i32) {
            (*this).state_ = std___cpp2rust_regex_scanner_char__state_normal;
            (*this).token = std___cpp2rust_regex_token_interval_end;
        } else {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 7 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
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
    unsafe fn eat_digits(this: LvalueRef<Self>, mut first: libc::c_char) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        basic_string_assign_80(LvalueRef::bind(&mut (*this).value), 1_usize, first);
        'loop_: while std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(
            (this).cast_const(),
        )) {
            {
                let mut __tmp_43 = { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                ((*this).value).pop();
                ((*this).value).push(__tmp_43);
                ((*this).value).push(0)
            };
        }
    }
    unsafe fn eat_escape(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 2 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        if std___cpp2rust_regex_scanner_char_::is_ecma(LvalueRef::bind((this).cast_const())) {
            std___cpp2rust_regex_scanner_char_::eat_escape_ecma(LvalueRef::bind(this));
        } else {
            std___cpp2rust_regex_scanner_char_::eat_escape_posix(LvalueRef::bind(this));
        }
    }
    unsafe fn find_escape(mut c: libc::c_char, escaped: LvalueRef<libc::c_char>) -> bool {
        let escaped = escaped.as_ptr() as *mut libc::c_char;
        if (c as i32) == (('b' as libc::c_char) as i32) {
            (*escaped) = '\x08' as libc::c_char;
        } else if (c as i32) == (('f' as libc::c_char) as i32) {
            (*escaped) = '\x0c' as libc::c_char;
        } else if (c as i32) == (('n' as libc::c_char) as i32) {
            (*escaped) = '\n' as libc::c_char;
        } else if (c as i32) == (('r' as libc::c_char) as i32) {
            (*escaped) = '\r' as libc::c_char;
        } else if (c as i32) == (('t' as libc::c_char) as i32) {
            (*escaped) = '\t' as libc::c_char;
        } else if (c as i32) == (('v' as libc::c_char) as i32) {
            (*escaped) = '\x0b' as libc::c_char;
        } else {
            return false;
        }
        return true;
    }
    unsafe fn eat_escape_ecma(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        let mut escaped: libc::c_char = '\0' as libc::c_char;
        if ((c as i32) == (('0' as libc::c_char) as i32))
            || ((((c as i32) != (('b' as libc::c_char) as i32))
                || (((*this).state_) == (std___cpp2rust_regex_scanner_char__state_in_bracket)))
                && (std___cpp2rust_regex_scanner_char_::find_escape(
                    std___cpp2rust_regex_ctype::narrow_7(c, '\0' as libc::c_char),
                    LvalueRef::bind(&mut escaped),
                )))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                escaped as libc::c_char,
            );
        } else if (c as i32) == (('b' as libc::c_char) as i32) {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_word_bound,
                ('p' as libc::c_char) as libc::c_char,
            );
        } else if (c as i32) == (('B' as libc::c_char) as i32) {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_word_bound,
                ('n' as libc::c_char) as libc::c_char,
            );
        } else if ((c as i32) == (('d' as libc::c_char) as i32))
            || ((c as i32) == (('D' as libc::c_char) as i32))
            || ((c as i32) == (('s' as libc::c_char) as i32))
            || ((c as i32) == (('S' as libc::c_char) as i32))
            || ((c as i32) == (('w' as libc::c_char) as i32))
            || ((c as i32) == (('W' as libc::c_char) as i32))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_quoted_class,
                c,
            );
        } else if (c as i32) == (('c' as libc::c_char) as i32) {
            if std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind((this).cast_const())) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_2(
                            __p,
                            2 as std_regex_constants_error_type,
                            c"invalid \'\\cX\' control character in regular expression".as_ptr(),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            ({
                let _c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
                std___cpp2rust_regex_scanner_char_::set(
                    LvalueRef::bind(this),
                    std___cpp2rust_regex_token_ord_char,
                    _c,
                )
            });
        } else if ((c as i32) == (('x' as libc::c_char) as i32))
            || ((c as i32) == (('u' as libc::c_char) as i32))
        {
            std___cpp2rust_regex_scanner_char_::eat_hexadecimal(
                LvalueRef::bind(this),
                if (c as i32) == (('x' as libc::c_char) as i32) {
                    2
                } else {
                    4
                },
            );
        } else if std___cpp2rust_regex_ctype::is_1(c, 8 as u32) {
            std___cpp2rust_regex_scanner_char_::eat_digits(LvalueRef::bind(this), c);
            (*this).token = std___cpp2rust_regex_token_backref;
        } else {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        }
    }
    unsafe fn eat_hexadecimal(this: LvalueRef<Self>, mut digits: i32) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        {
            ((*this).value).clear();
            ((*this).value).push(0)
        };
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (digits) {
                'for_body: {
                    if (std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(
                        (this).cast_const(),
                    ))) || (!(std___cpp2rust_regex_ctype::is_1(
                        (&mut (*this)).text_[(*this).position_],
                        16 as u32,
                    ))) {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut std_regex_error =
                                    Box::leak(Box::new(<std_regex_error>::zero_init()));
                                std_regex_error::constructor_2(
                                    __p,
                                    2 as std_regex_constants_error_type,
                                    if (digits) == (2) {
                                        c"Invalid \'\\xNN\' control character in regular expression"
                                            .as_ptr()
                                    } else {
                                        c"Invalid \'\\uNNNN\' control character in regular expression" .as_ptr()
                                    },
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
                                ("St13runtime_error", |__p| {
                                    Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                                }),
                                ("St9exception", |__p| {
                                    Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                                }),
                            ],
                        );
                    }
                    {
                        let mut __tmp_44 =
                            { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                        ((*this).value).pop();
                        ((*this).value).push(__tmp_44);
                        ((*this).value).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        (*this).token = std___cpp2rust_regex_token_hex_num;
    }
    unsafe fn eat_escape_posix(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_];
        let narrow: libc::c_char = std___cpp2rust_regex_ctype::narrow_7(c, '\0' as libc::c_char);
        if ((narrow as i32) != (('\0' as libc::c_char) as i32))
            && ((((*this).special_).find_chars(&[narrow], 0_usize)) != (usize::MAX))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        } else if std___cpp2rust_regex_scanner_char_::is_awk(LvalueRef::bind((this).cast_const())) {
            std___cpp2rust_regex_scanner_char_::eat_escape_awk(LvalueRef::bind(this));
            return;
        } else if (std___cpp2rust_regex_scanner_char_::is_basic(LvalueRef::bind(
            (this).cast_const(),
        ))) && (std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(
            (this).cast_const(),
        ))) && ((c as i32) != (('0' as libc::c_char) as i32))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_backref,
                c,
            );
        } else {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        }
        (*this).position_.prefix_inc();
    }
    unsafe fn eat_escape_awk(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        let mut escaped: libc::c_char = '\0' as libc::c_char;
        if ((c as i32) == (('\"' as libc::c_char) as i32))
            || ((c as i32) == (('/' as libc::c_char) as i32))
            || ((c as i32) == (('\\' as libc::c_char) as i32))
        {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                c,
            );
        } else if (c as i32) == (('a' as libc::c_char) as i32) {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                ('\x07' as libc::c_char) as libc::c_char,
            );
        } else if std___cpp2rust_regex_scanner_char_::find_escape(
            std___cpp2rust_regex_ctype::narrow_7(c, '\0' as libc::c_char),
            LvalueRef::bind(&mut escaped),
        ) {
            std___cpp2rust_regex_scanner_char_::set(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
                escaped as libc::c_char,
            );
        } else if ((c as i32) >= (('0' as libc::c_char) as i32))
            && ((c as i32) <= (('7' as libc::c_char) as i32))
        {
            basic_string_assign_80(LvalueRef::bind(&mut (*this).value), 1_usize, c);
            {
                let mut i: i32 = 0;
                'loop_: while ((i) < (2))
                    && (!(std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(
                        (this).cast_const(),
                    ))))
                    && (((&mut (*this)).text_[(*this).position_] as i32)
                        >= (('0' as libc::c_char) as i32))
                    && (((&mut (*this)).text_[(*this).position_] as i32)
                        <= (('7' as libc::c_char) as i32))
                {
                    'for_body: {
                        {
                            let mut __tmp_45 =
                                { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                            ((*this).value).pop();
                            ((*this).value).push(__tmp_45);
                            ((*this).value).push(0)
                        };
                    }
                    i.prefix_inc();
                }
            }
            (*this).token = std___cpp2rust_regex_token_oct_num;
        } else {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 2 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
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
    unsafe fn eat_class(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        let c: libc::c_char = (&mut (*this)).text_[(*this).position_.postfix_inc()];
        {
            ((*this).value).clear();
            ((*this).value).push(0)
        };
        'loop_: while (!(std___cpp2rust_regex_scanner_char_::at_end(LvalueRef::bind(
            (this).cast_const(),
        )))) && (((&mut (*this)).text_[(*this).position_] as i32) != (c as i32))
        {
            {
                let mut __tmp_46 = { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                ((*this).value).pop();
                ((*this).value).push(__tmp_46);
                ((*this).value).push(0)
            };
        }
        if (((((*this).text_).len() - 1).wrapping_sub((*this).position_)) < (2_usize))
            || (((&mut (*this)).text_[((*this).position_).wrapping_add(1_usize)] as i32)
                != ((']' as libc::c_char) as i32))
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(
                        __p,
                        if (c as i32) == ((':' as libc::c_char) as i32) {
                            *std::cell::LazyCell::force_mut(&mut *&raw mut error_ctype_46)
                        } else {
                            *std::cell::LazyCell::force_mut(&mut *&raw mut error_collate_45)
                        },
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        (*this).position_ = ((*this).position_).wrapping_add(2_usize);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_scanner_char_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_scanner_char_;
        (&raw mut (*this).token).write((*_a0).token);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).position_).write((*_a0).position_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).special_).write(std::mem::replace(&mut (*_a0).special_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).special_));
            }
        });
        (&raw mut (*this).state_).write((*_a0).state_);
        (&raw mut (*this).at_bracket_start_).write((*_a0).at_bracket_start_);
    }
}
pub type std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = i32;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 0;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 1;
pub const std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class:
    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
    pub start: i64,
    pub end: i64,
}
impl std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
    pub unsafe fn constructor_1(this: *mut Self, mut id: i64) {
        (&raw mut (*this).start).write(id);
        (&raw mut (*this).end).write(id);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut start: i64, mut end: i64) {
        (&raw mut (*this).start).write(start);
        (&raw mut (*this).end).write(end);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_compiler_std_regex_traits_char__ {
    pub automaton: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
    flags_: std_regex_constants_syntax_option_type,
    scanner_: std___cpp2rust_regex_scanner_char_,
    value_: Vec<libc::c_char>,
    stack_: CxxVector<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
    open_: CxxVector<u64>,
    copies_: CxxVector<i64>,
}
impl std___cpp2rust_regex_compiler_std_regex_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut flags: std_regex_constants_syntax_option_type,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        {
            temporary!(__tmp_47: std_regex_constants_syntax_option_type = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_47 =
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags,)
                );
                make_shared_13(
                    &raw mut (*this).automaton,
                    RvalueRef::bind(&mut __tmp_47),
                    LvalueRef::bind(traits),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton));
            }
        });
        (&raw mut (*this).flags_)
            .write(std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags));
        std___cpp2rust_regex_scanner_char_::constructor_1(
            &raw mut (*this).scanner_,
            LvalueRef::bind(text),
            std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).scanner_));
            }
        });
        (&raw mut (*this).value_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
        Constructor::construct(&raw mut (*this).stack_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        Constructor::construct(&raw mut (*this).open_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).open_));
            }
        });
        Constructor::construct(&raw mut (*this).copies_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).copies_));
            }
        });
        object!(
            all,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1({
                let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                let _index: usize =
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::begin_subexpression(
                        LvalueRef::bind(this),
                    );
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind(__object),
                    std___cpp2rust_regex_opcode_subexpr_begin,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    _index,
                    false,
                )
            })
        );
        std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(this));
        if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_eof,
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 5 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_48: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_48 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                        LvalueRef::bind(this),
                    )
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut all),
                    LvalueRef::bind(&mut __tmp_48),
                )
            }
        };
        {
            let __object = this;
            let _id: i64 = {
                let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                let _index: usize =
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::end_subexpression(
                        LvalueRef::bind(this),
                    );
                std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                    LvalueRef::bind(__object),
                    std___cpp2rust_regex_opcode_subexpr_end,
                    -1_i32 as i64,
                    -1_i32 as i64,
                    _index,
                    false,
                )
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut all),
                _id,
            )
        };
        {
            let __object = this;
            let _id: i64  = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_accept ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut all),
                _id,
            )
        };
        std___cpp2rust_regex_automaton_std_regex_traits_char__::eliminate_dummies ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , ) ;
    }
    unsafe fn validate(
        mut flags: std_regex_constants_syntax_option_type,
    ) -> std_regex_constants_syntax_option_type {
        let grammar: std_regex_constants_syntax_option_type = {
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_29(_a, {
                let _a: std_regex_constants_syntax_option_type = {
                    let _a: std_regex_constants_syntax_option_type = {
                        let _a: std_regex_constants_syntax_option_type = {
                            let _a: std_regex_constants_syntax_option_type = {
                                let _a: std_regex_constants_syntax_option_type =
                                    16 as std_regex_constants_syntax_option_type;
                                operator_bitor_30(_a, 32 as std_regex_constants_syntax_option_type)
                            };
                            operator_bitor_30(_a, 64 as std_regex_constants_syntax_option_type)
                        };
                        operator_bitor_30(_a, 128 as std_regex_constants_syntax_option_type)
                    };
                    operator_bitor_30(_a, 256 as std_regex_constants_syntax_option_type)
                };
                operator_bitor_30(_a, 512 as std_regex_constants_syntax_option_type)
            })
        };
        if (grammar as u32) == (0_u32) {
            return {
                let _a: std_regex_constants_syntax_option_type = flags;
                operator_bitor_30(_a, 16 as std_regex_constants_syntax_option_type)
            };
        }
        if ((grammar as u32) & ((grammar as u32).wrapping_sub(1_u32))) != (0_u32) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        std_regex_constants_error_type___cpp2rust_error_grammar,
                        c"conflicting grammar options".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return flags;
    }
    unsafe fn begin_subexpression(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let index : usize = ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . subexpressions .postfix_inc() ;
        CxxVector::push_back((&mut (*this).open_).bind_lvalue(), index as u64);
        return index;
    }
    unsafe fn end_subexpression(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let index: usize = (*((*this).open_).back()) as usize;
        CxxVector::pop_back((&mut (*this).open_).bind_lvalue());
        return index;
    }
    unsafe fn push(
        this: LvalueRef<Self>,
        mut s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        CxxVector::push_back((&mut (*this).stack_).bind_lvalue(), s);
    }
    unsafe fn pop(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let top: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
            *((*this).stack_).back();
        CxxVector::pop_back((&mut (*this).stack_).bind_lvalue());
        return top;
    }
    unsafe fn append_7(
        this: LvalueRef<Self>,
        to: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
        mut id: i64,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let to = to.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
        (*(( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).element(   ( * to ) . end as usize    )) . next = id ;
        (*to).end = id;
    }
    unsafe fn append_8(
        this: LvalueRef<Self>,
        to: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
        s: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let to = to.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
        let s = s.as_ptr() as *const std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
        (*(( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).element(   ( * to ) . end as usize    )) . next = ( * s ) . start ;
        (*to).end = (*s).end;
    }
    unsafe fn clone(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    ) -> std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let s = s.as_ptr() as *const std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
        {
            temporary!(__tmp_49: i64 = ZeroInitialization::zero_init());
            {
                let _self_: *mut CxxVector<i64> = &mut (*this).copies_;
                let _n: usize  = (( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).size() ;
                temporary!(__tmp_49 = -1_i32 as i64);
                throwing_vector_resize_81(
                    LvalueRef::bind(_self_),
                    _n,
                    LvalueRef::bind(&mut __tmp_49),
                )
            }
        };
        object!(pending, CxxVector<i64>, |pending| Constructor::construct(
            pending,
            (1_usize, (&(*s).start).bind_lvalue_const())
        ));
        object!(originals, CxxVector<i64>, |originals| {
            Constructor::construct(originals, ())
        });
        'loop_: while !((pending).empty()) {
            let id: i64 = *(pending).back();
            CxxVector::pop_back((&mut pending).bind_lvalue());
            if (*((*this).copies_).element(id as usize)) != (-1_i32 as i64) {
                continue 'loop_;
            }
            let state : std___cpp2rust_regex_state =  *(( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).element(   id as usize    )  ;
            (*(( * this ) . copies_ ).element(   id as usize    )) = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert_state ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , LvalueRef ::bind ( & state ) , ) ;
            CxxVector::push_back((&mut originals).bind_lvalue(), id);
            if (std___cpp2rust_regex_state::has_alt(LvalueRef::bind(&raw const state)))
                && ((state.alt) != (-1_i32 as i64))
            {
                CxxVector::push_back((&mut pending).bind_lvalue(), state.alt);
            }
            if ((id) != ((*s).end)) && ((state.next) != (-1_i32 as i64)) {
                CxxVector::push_back((&mut pending).bind_lvalue(), state.next);
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((originals).size()) {
                'for_body: {
                    let id: i64 = *match ({ (*(originals).element(i)) as usize },) {
                        (mut __tmp_50,) => &mut *((*this).copies_).element(__tmp_50),
                    };
                    let mut state : std___cpp2rust_regex_state =  *(( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).element(   id as usize    )  ;
                    if (state.next) != (-1_i32 as i64) {
                        state.next = *((*this).copies_).element(state.next as usize);
                    }
                    if (std___cpp2rust_regex_state::has_alt(LvalueRef::bind(&raw const state)))
                        && ((state.alt) != (-1_i32 as i64))
                    {
                        state.alt = *((*this).copies_).element(state.alt as usize);
                    }
                    (*(( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).element(   id as usize    )) = state ;
                }
                i.prefix_inc();
            }
        }
        object!(
            copy,
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(
                *((*this).copies_).element((*s).start as usize),
                *((*this).copies_).element((*s).end as usize)
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((originals).size()) {
                'for_body: {
                    (*match ({ (*(originals).element(i)) as usize },) {
                        (mut __tmp_51,) => &mut *((*this).copies_).element(__tmp_51),
                    }) = -1_i32 as i64;
                }
                i.prefix_inc();
            }
        }
        return copy;
    }
    unsafe fn accept(this: LvalueRef<Self>, mut token: std___cpp2rust_regex_token) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if ((*this).scanner_.token) != (token) {
            return false;
        }
        {
            temporary!(__tmp_52: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _self_: *mut Vec<libc::c_char> = &mut (*this).value_;
                temporary!(
                    __tmp_52 = RandomAccessIterator::Vec(((*this).scanner_.value).as_mut_ptr())
                );
                temporary!(
                    __tmp_53 = RandomAccessIterator::Vec(
                        ((*this).scanner_.value)
                            .as_mut_ptr()
                            .add(((*this).scanner_.value).len() - 1)
                    )
                );
                basic_string_assign_82(
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_52),
                    ParameterObject::bind(&mut __tmp_53),
                )
            }
        };
        std___cpp2rust_regex_scanner_char_::advance(LvalueRef::bind(&raw mut (*this).scanner_));
        return true;
    }
    unsafe fn number(this: LvalueRef<Self>, mut radix: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let mut n: i32 = 0;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).value_).len() - 1) {
                'for_body: {
                    if (::libcc2rs::mul_overflow_unsafe(n, radix, &mut n as *mut i32))
                        || (::libcc2rs::add_overflow_unsafe(
                            n,
                            {
                                let __object = &raw const ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                                let _c: libc::c_char = (&mut (*this)).value_[i];
                                std_regex_traits_char_::value(LvalueRef::bind(__object), _c, radix)
                            },
                            &mut n as *mut i32,
                        ))
                    {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut std_regex_error =
                                    Box::leak(Box::new(<std_regex_error>::zero_init()));
                                std_regex_error::constructor_2(
                                    __p,
                                    3 as std_regex_constants_error_type,
                                    c"invalid back reference".as_ptr(),
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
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
                i.prefix_inc();
            }
        }
        return n;
    }
    unsafe fn disjunction(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        std___cpp2rust_regex_compiler_std_regex_traits_char__::alternative(LvalueRef::bind(this));
        'loop_: while std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_or_,
        ) {
            let mut left: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            std___cpp2rust_regex_compiler_std_regex_traits_char__::alternative(LvalueRef::bind(
                this,
            ));
            let mut right: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            let end : i64 = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut left),
                end,
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut right),
                end,
            );
            {
                let __object = this;
                let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(
                        &raw mut __v,
                        {
                            let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                            let _next: i64 = right.start;
                            let _alt: i64 = left.start;
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                                LvalueRef::bind(__object),
                                std___cpp2rust_regex_opcode_alternative,
                                _next,
                                _alt,
                                0_usize,
                                false,
                            )
                        },
                        end,
                    );
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(__object),
                    _s,
                )
            };
        }
    }
    unsafe fn alternative(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        object!(all, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ));
        'loop_: while std___cpp2rust_regex_compiler_std_regex_traits_char__::term(LvalueRef::bind(
            this,
        )) {
            {
                temporary!(__tmp_54: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_54 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                            LvalueRef::bind(this),
                        )
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut all),
                        LvalueRef::bind(&mut __tmp_54),
                    )
                }
            };
        }
        ({
            let __object = this;
            let _id: i64  = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(__object),
                LvalueRef::bind(&mut all),
                _id,
            )
        });
        std___cpp2rust_regex_compiler_std_regex_traits_char__::push(LvalueRef::bind(this), all);
    }
    unsafe fn term(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::assertion(LvalueRef::bind(this)) {
            return true;
        }
        if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::atom(LvalueRef::bind(this))) {
            return false;
        }
        'loop_: while std___cpp2rust_regex_compiler_std_regex_traits_char__::quantifier(
            LvalueRef::bind(this),
        ) {}
        return true;
    }
    unsafe fn assertion(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_line_begin,
        ) {
            {
                let __object = this;
                let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(&raw mut __v, std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_line_begin ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ) ;
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(__object),
                    _s,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_line_end,
        ) {
            {
                let __object = this;
                let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(&raw mut __v, std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_line_end ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ) ;
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(__object),
                    _s,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_word_bound,
        ) {
            {
                let __object = this;
                let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                        &raw mut __v,
                        {
                            let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                            let _negated: bool = ((&mut (*this)).value_[0_usize] as i32)
                                == (('n' as libc::c_char) as i32);
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                                LvalueRef::bind(__object),
                                std___cpp2rust_regex_opcode_word_boundary,
                                -1_i32 as i64,
                                -1_i32 as i64,
                                0_usize,
                                _negated,
                            )
                        },
                    );
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(__object),
                    _s,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_subexpr_lookahead_begin,
        ) {
            let negated: bool =
                ((&mut (*this)).value_[0_usize] as i32) == (('n' as libc::c_char) as i32);
            std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(
                this,
            ));
            if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_subexpr_end,
            )) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_1(__p, 5 as std_regex_constants_error_type);
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            let mut inner: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            {
                let __object = this;
                let _id: i64  = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_accept ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut inner),
                    _id,
                )
            };
            {
                let __object = this;
                let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(&raw mut __v, std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_lookahead ,   - 1_i32 as i64   , inner . start , 0_usize , negated , ) ) ;
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                    LvalueRef::bind(__object),
                    _s,
                )
            };
        } else {
            return false;
        }
        return true;
    }
    unsafe fn lazy(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        return ((({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && (std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_opt,
            ));
    }
    unsafe fn repeat(this: LvalueRef<Self>, mut next: i64, mut alt: i64, mut is_lazy: bool) -> i64 {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        return std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_repeat , next , alt , 0_usize , is_lazy , ) ;
    }
    unsafe fn quantifier(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_closure0,
        ) {
            let is_lazy: bool =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(this));
            let mut body: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            object!(
                loop_,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this),
                        -1_i32 as i64,
                        body.start,
                        is_lazy,
                    )
                )
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut body),
                LvalueRef::bind(&loop_),
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this),
                loop_,
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_closure1,
        ) {
            let is_lazy: bool =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(this));
            let mut body: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            {
                let __object = this;
                let _to: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                    &mut body;
                let _id: i64 = std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                    LvalueRef::bind(this),
                    -1_i32 as i64,
                    body.start,
                    is_lazy,
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_to),
                    _id,
                )
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this),
                body,
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_opt,
        ) {
            let is_lazy: bool =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(this));
            let mut body: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
            let end : i64 = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
            object!(
                optional,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this),
                        -1_i32 as i64,
                        body.start,
                        is_lazy,
                    )
                )
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut body),
                end,
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut optional),
                end,
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(this),
                optional,
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_interval_begin,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::interval(LvalueRef::bind(this));
        } else {
            return false;
        }
        return true;
    }
    unsafe fn interval(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_dup_count,
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 7 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        let body: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
            std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(LvalueRef::bind(this));
        object!(all, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ));
        let least: i64 = std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
            LvalueRef::bind(this),
            10,
        ) as i64;
        let mut optional: i64 = 0_i64;
        let mut unbounded: bool = false;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_comma,
        ) {
            if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_dup_count,
            ) {
                optional = (std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                    LvalueRef::bind(this),
                    10,
                ) as i64)
                    - (least);
            } else {
                unbounded = true;
            }
        }
        if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_interval_end,
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 6 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        let is_lazy: bool =
            std___cpp2rust_regex_compiler_std_regex_traits_char__::lazy(LvalueRef::bind(this));
        {
            let mut i: i64 = 0_i64;
            'loop_: while (i) < (least) {
                'for_body: {
                    {
                        temporary!(__tmp_55: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                        {
                            let __object = this;
                            temporary!(
                                __tmp_55 =
                                    std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                                        LvalueRef::bind(this),
                                        LvalueRef::bind(&body),
                                    )
                            );
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut all),
                                LvalueRef::bind(&mut __tmp_55),
                            )
                        }
                    };
                }
                i.prefix_inc();
            }
        }
        if unbounded {
            let mut copy: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&body),
                );
            object!(
                loop_,
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat(
                        LvalueRef::bind(this),
                        -1_i32 as i64,
                        copy.start,
                        is_lazy,
                    )
                )
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut copy),
                LvalueRef::bind(&loop_),
            );
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut all),
                LvalueRef::bind(&loop_),
            );
        } else {
            if (optional) < (0_i64) {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_1(__p, 7 as std_regex_constants_error_type);
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            let end : i64 = std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ;
            {
                let mut i: i64 = 0_i64;
                'loop_: while (i) < (optional) {
                    'for_body: {
                        let copy: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                                LvalueRef::bind(this),
                                LvalueRef::bind(&body),
                            );
                        {
                            temporary!(__tmp_56: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                            {
                                let __object = this;
                                temporary!(__tmp_56, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(&raw mut __tmp_56, std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat ( LvalueRef::bind(this ) , end , copy . start , is_lazy , ) , copy . end ) );
                                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(&mut all),
                                    LvalueRef::bind(&mut __tmp_56),
                                )
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut all),
                end,
            );
        }
        std___cpp2rust_regex_compiler_std_regex_traits_char__::push(LvalueRef::bind(this), all);
    }
    unsafe fn push_matcher(
        this: LvalueRef<Self>,
        matcher: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let matcher =
            matcher.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        CxxVector::push_back((& mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . matchers ).bind_lvalue(), (matcher ).bind_lvalue_const()) ;
        {
            let __object = this;
            let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                    ZeroInitialization::zero_init();
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                    &raw mut __v,
                    {
                        let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                        let _index: usize  = ( (( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . matchers ).size() ) . wrapping_sub ( 1_usize ) ;
                        std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                            LvalueRef::bind(__object),
                            std___cpp2rust_regex_opcode_match,
                            -1_i32 as i64,
                            -1_i32 as i64,
                            _index,
                            false,
                        )
                    },
                );
                __v
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(__object),
                _s,
            )
        };
    }
    unsafe fn group(
        this: LvalueRef<Self>,
        mut all: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
        mut captures: bool,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        std___cpp2rust_regex_compiler_std_regex_traits_char__::disjunction(LvalueRef::bind(this));
        if !(std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_subexpr_end,
        )) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_1(__p, 5 as std_regex_constants_error_type);
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        {
            temporary!(__tmp_57: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_57 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                        LvalueRef::bind(this),
                    )
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut all),
                    LvalueRef::bind(&mut __tmp_57),
                )
            }
        };
        if captures {
            {
                let __object = this;
                let _id: i64 = {
                    let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                    let _index: usize =
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::end_subexpression(
                            LvalueRef::bind(this),
                        );
                    std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                        LvalueRef::bind(__object),
                        std___cpp2rust_regex_opcode_subexpr_end,
                        -1_i32 as i64,
                        -1_i32 as i64,
                        _index,
                        false,
                    )
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_7(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut all),
                    _id,
                )
            };
        }
        std___cpp2rust_regex_compiler_std_regex_traits_char__::push(LvalueRef::bind(this), all);
    }
    unsafe fn atom(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_anychar,
        ) {
            {
                temporary!(__tmp_58: std___cpp2rust_regex_matcher_std_regex_traits_char__ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_58,
                        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                            &raw mut __tmp_58,
                            if (({
                                let _a: std_regex_constants_syntax_option_type = (*this).flags_;
                                operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
                            }) as u32)
                                != (0_u32)
                            {
                                std___cpp2rust_regex_matcher_kind_any_ecma
                            } else {
                                std___cpp2rust_regex_matcher_kind_any_posix
                            },
                            (*this).flags_
                        )
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut __tmp_58),
                    )
                }
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
            this,
        )) {
            object!(
                matcher,
                std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                    std___cpp2rust_regex_matcher_kind_character,
                    (*this).flags_
                )
            );
            matcher.character = {
                let __object = &raw const matcher;
                let _c: libc::c_char = (&mut (*this)).value_[0_usize];
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                    LvalueRef::bind(__object),
                    _c,
                    LvalueRef::bind(_traits),
                )
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                LvalueRef::bind(this),
                LvalueRef::bind(&matcher),
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_backref,
        ) {
            {
                let __object = this;
                let _index: usize = std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                    LvalueRef::bind(this),
                    10,
                ) as usize;
                std___cpp2rust_regex_compiler_std_regex_traits_char__::back_reference(
                    LvalueRef::bind(__object),
                    _index,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_quoted_class,
        ) {
            object!(
                matcher,
                std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                    std___cpp2rust_regex_matcher_kind_bracket,
                    (*this).flags_
                )
            );
            matcher.negated = std___cpp2rust_regex_compiler_std_regex_traits_char__::is_upper(
                (&mut (*this)).value_[0_usize],
            );
            {
                let __object = &raw mut matcher;
                let _name: *const Vec<libc::c_char> = &(*this).value_;
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_name),
                    LvalueRef::bind(_traits),
                    false,
                )
            };
            std___cpp2rust_regex_matcher_std_regex_traits_char__::fill_cache ( LvalueRef::bind(&raw mut matcher ) , LvalueRef ::bind ( & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ) , ) ;
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
                LvalueRef::bind(this),
                LvalueRef::bind(&matcher),
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_subexpr_no_group_begin,
        ) {
            {
                let __object = this;
                let _all: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(&raw mut __v, std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_dummy ,   - 1_i32 as i64   ,   - 1_i32 as i64   , 0_usize , false , ) ) ;
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::group(
                    LvalueRef::bind(__object),
                    _all,
                    false,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_subexpr_begin,
        ) {
            {
                let __object = this;
                let _all: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                    let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(
                        &raw mut __v,
                        {
                            let __object = &raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ;
                            let _index: usize  = std___cpp2rust_regex_compiler_std_regex_traits_char__::begin_subexpression ( LvalueRef::bind(this ) , ) ;
                            std___cpp2rust_regex_automaton_std_regex_traits_char__::insert(
                                LvalueRef::bind(__object),
                                std___cpp2rust_regex_opcode_subexpr_begin,
                                -1_i32 as i64,
                                -1_i32 as i64,
                                _index,
                                false,
                            )
                        },
                    );
                    __v
                };
                std___cpp2rust_regex_compiler_std_regex_traits_char__::group(
                    LvalueRef::bind(__object),
                    _all,
                    true,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_neg_begin,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket(
                LvalueRef::bind(this),
                true,
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_begin,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket(
                LvalueRef::bind(this),
                false,
            );
        } else {
            return false;
        }
        return true;
    }
    unsafe fn back_reference(this: LvalueRef<Self>, mut index: usize) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 1024 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        11 as std_regex_constants_error_type,
                        c"Unexpected back-reference in polynomial mode.".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        if   ( index ) >= ( ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . subexpressions )   { ::libcc2rs::throw_unsafe({ let __p: *mut std_regex_error  = Box::leak(Box::new(<std_regex_error >::zero_init())); std_regex_error::constructor_2(__p,  3 as std_regex_constants_error_type   , c"Back-reference index exceeds current sub-expression count." .as_ptr() ) ;
__p } , "regex_error", [("St11regex_error", |__p| Box::new(__p)), ("St13runtime_error", |__p| Box::new( base_ptr!(__p, __base) as *mut std_runtime_error  )), ("St9exception", |__p| Box::new( base_ptr!(__p, __base.__base) as *mut std_exception  )), ]) ;
}
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).open_).size()) {
                'for_body: {
                    if (index) == ((*((*this).open_).element(i)) as usize) {
                        ::libcc2rs::throw_unsafe(
                            {
                                let __p: *mut std_regex_error =
                                    Box::leak(Box::new(<std_regex_error>::zero_init()));
                                std_regex_error::constructor_2(
                                    __p,
                                    3 as std_regex_constants_error_type,
                                    c"Back-reference referred to an opened sub-expression."
                                        .as_ptr(),
                                );
                                __p
                            },
                            "regex_error",
                            [
                                ("St11regex_error", |__p| Box::new(__p)),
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
                i.prefix_inc();
            }
        }
        ({
            let __object = this;
            let _s: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = {
                let mut __v: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
                    ZeroInitialization::zero_init();
                std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_1(&raw mut __v, std___cpp2rust_regex_automaton_std_regex_traits_char__::insert ( LvalueRef::bind(&raw mut ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) ) , std___cpp2rust_regex_opcode_backref ,   - 1_i32 as i64   ,   - 1_i32 as i64   , index , false , ) ) ;
                __v
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::push(
                LvalueRef::bind(__object),
                _s,
            )
        });
    }
    unsafe fn is_upper(mut c: libc::c_char) -> bool {
        return ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32));
    }
    unsafe fn character(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_oct_num,
        ) {
            let c: i32 = std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                LvalueRef::bind(this),
                8,
            );
            basic_string_assign_80(
                LvalueRef::bind(&mut (*this).value_),
                1_usize,
                c as libc::c_char,
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_hex_num,
        ) {
            let c: i32 = std___cpp2rust_regex_compiler_std_regex_traits_char__::number(
                LvalueRef::bind(this),
                16,
            );
            basic_string_assign_80(
                LvalueRef::bind(&mut (*this).value_),
                1_usize,
                c as libc::c_char,
            );
        } else {
            return std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_ord_char,
            );
        }
        return true;
    }
    unsafe fn bracket(this: LvalueRef<Self>, mut negated: bool) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        object!(
            matcher,
            std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                std___cpp2rust_regex_matcher_kind_bracket,
                (*this).flags_
            )
        );
        matcher.negated = negated;
        let mut last: std___cpp2rust_regex_compiler_std_regex_traits_char___last_item =
            std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none;
        let mut last_character: libc::c_char = 0 as libc::c_char;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(this)) {
            last = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            last_character = (&mut (*this)).value_[0_usize];
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_dash,
        ) {
            last = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            last_character = '-' as libc::c_char;
        }
        'loop_: while std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket_item(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut matcher),
            LvalueRef::bind(&mut last),
            LvalueRef::bind(&mut last_character),
        ) {}
        std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut matcher),
            last,
            last_character,
        );
        std___cpp2rust_regex_matcher_std_regex_traits_char__::fill_cache ( LvalueRef::bind(&raw mut matcher ) , LvalueRef ::bind ( & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ) , ) ;
        std___cpp2rust_regex_compiler_std_regex_traits_char__::push_matcher(
            LvalueRef::bind(this),
            LvalueRef::bind(&matcher),
        );
    }
    unsafe fn add_last(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        mut last: std___cpp2rust_regex_compiler_std_regex_traits_char___last_item,
        mut last_character: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let matcher = matcher.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        if (last) == (std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character) {
            CxxVector::push_back((& mut ( * matcher ) . characters ).bind_lvalue(),  std___cpp2rust_regex_matcher_std_regex_traits_char__::translate ( LvalueRef::bind(&raw const ( * matcher ) ) , last_character , LvalueRef ::bind ( & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ) , )  ) ;
        }
    }
    unsafe fn bracket_item(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        last: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___last_item>,
        last_character: LvalueRef<libc::c_char>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let matcher = matcher.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let last =
            last.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char___last_item;
        let last_character = last_character.as_ptr() as *mut libc::c_char;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_end,
        ) {
            return false;
        }
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_collsymbol,
        ) {
            let mut symbol: Vec<libc::c_char> = vec![0];
            let _dtor_symbol = DestroyGuard::new(&raw mut symbol);
            {
                let __object = &raw mut (*matcher);
                let _name: *const Vec<libc::c_char> = &(*this).value_;
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_collating_element(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_name),
                    LvalueRef::bind(_traits),
                    LvalueRef::bind(&mut symbol),
                )
            };
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            if ((symbol).len() - 1) == (1_usize) {
                (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
                (*last_character) = symbol[0_usize];
            } else {
                (*last) =
                    std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class;
            }
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_equiv_class_name,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class;
            {
                let __object = &raw mut (*matcher);
                let _name: *const Vec<libc::c_char> = &(*this).value_;
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_equivalence_class(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_name),
                    LvalueRef::bind(_traits),
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_char_class_name,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class;
            {
                let __object = &raw mut (*matcher);
                let _name: *const Vec<libc::c_char> = &(*this).value_;
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_name),
                    LvalueRef::bind(_traits),
                    false,
                )
            };
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
            this,
        )) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            (*last_character) = (&mut (*this)).value_[0_usize];
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_dash,
        ) {
            return std___cpp2rust_regex_compiler_std_regex_traits_char__::bracket_dash(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                LvalueRef::bind(last),
                LvalueRef::bind(last_character),
            );
        } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_quoted_class,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class;
            {
                let __object = &raw mut (*matcher);
                let _name: *const Vec<libc::c_char> = &(*this).value_;
                let _traits: *const std_regex_traits_char_  = & ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . traits ;
                let _negate: bool = std___cpp2rust_regex_compiler_std_regex_traits_char__::is_upper(
                    (&mut (*this)).value_[0_usize],
                );
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_class(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(_name),
                    LvalueRef::bind(_traits),
                    _negate,
                )
            };
        } else {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        4 as std_regex_constants_error_type,
                        c"Unexpected character within \'[...]\' in regular expression".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return true;
    }
    unsafe fn bracket_dash(
        this: LvalueRef<Self>,
        matcher: LvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
        last: LvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___last_item>,
        last_character: LvalueRef<libc::c_char>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        let matcher = matcher.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let last =
            last.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char___last_item;
        let last_character = last_character.as_ptr() as *mut libc::c_char;
        if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
            LvalueRef::bind(this),
            std___cpp2rust_regex_token_bracket_end,
        ) {
            std___cpp2rust_regex_compiler_std_regex_traits_char__::add_last(
                LvalueRef::bind(this),
                LvalueRef::bind(matcher),
                *last,
                *last_character,
            );
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            (*last_character) = '-' as libc::c_char;
            return false;
        }
        if (*last) == (std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_char_class) {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        8 as std_regex_constants_error_type,
                        c"Invalid start of \'[x-x]\' range in regular expression".as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        if (*last) == (std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character) {
            if std___cpp2rust_regex_compiler_std_regex_traits_char__::character(LvalueRef::bind(
                this,
            )) {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_range(
                    LvalueRef::bind(&raw mut (*matcher)),
                    *last_character,
                    (&mut (*this)).value_[0_usize],
                );
            } else if std___cpp2rust_regex_compiler_std_regex_traits_char__::accept(
                LvalueRef::bind(this),
                std___cpp2rust_regex_token_bracket_dash,
            ) {
                std___cpp2rust_regex_matcher_std_regex_traits_char__::add_range(
                    LvalueRef::bind(&raw mut (*matcher)),
                    *last_character,
                    '-' as libc::c_char,
                );
            } else {
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_regex_error =
                            Box::leak(Box::new(<std_regex_error>::zero_init()));
                        std_regex_error::constructor_2(
                            __p,
                            8 as std_regex_constants_error_type,
                            c"Invalid end of \'[x-x]\' range in regular expression".as_ptr(),
                        );
                        __p
                    },
                    "regex_error",
                    [
                        ("St11regex_error", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                );
            }
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_none;
        } else if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            (*last) = std___cpp2rust_regex_compiler_std_regex_traits_char___last_item_character;
            (*last_character) = '-' as libc::c_char;
        } else {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_regex_error =
                        Box::leak(Box::new(<std_regex_error>::zero_init()));
                    std_regex_error::constructor_2(
                        __p,
                        8 as std_regex_constants_error_type,
                        c"Invalid location of \'-\' within \'[...]\' in POSIX regular expression"
                            .as_ptr(),
                    );
                    __p
                },
                "regex_error",
                [
                    ("St11regex_error", |__p| Box::new(__p)),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                    }),
                ],
            );
        }
        return true;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_compiler_std_regex_traits_char__;
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            &raw mut (*this).automaton,
            LvalueRef::bind(&(*_a0).automaton),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton));
            }
        });
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).scanner_).write((*_a0).scanner_.clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).scanner_));
            }
        });
        (&raw mut (*this).value_).write(((*_a0).value_).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
        Constructor::construct(
            &raw mut (*this).stack_,
            ((&(*_a0).stack_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        Constructor::construct(
            &raw mut (*this).open_,
            ((&(*_a0).open_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).open_));
            }
        });
        Constructor::construct(
            &raw mut (*this).copies_,
            ((&(*_a0).copies_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).copies_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char__;
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            &raw mut (*this).automaton,
            RvalueRef::bind(&mut (*_a0).automaton),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton));
            }
        });
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std___cpp2rust_regex_scanner_char_::constructor_4(
            &raw mut (*this).scanner_,
            RvalueRef::bind(&mut (*_a0).scanner_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).scanner_));
            }
        });
        (&raw mut (*this).value_).write(std::mem::replace(&mut (*_a0).value_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value_));
            }
        });
        Constructor::construct(
            &raw mut (*this).stack_,
            ((&mut (*_a0).stack_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).stack_));
            }
        });
        Constructor::construct(&raw mut (*this).open_, ((&mut (*_a0).open_).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).open_));
            }
        });
        Constructor::construct(
            &raw mut (*this).copies_,
            ((&mut (*_a0).copies_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).copies_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_regex_char__std_regex_traits_char__ {
    flags_: std_regex_constants_syntax_option_type,
    traits_: std_regex_traits_char_,
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
}
impl std_basic_regex_char__std_regex_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        (&raw mut (*this).flags_).write(0_u32);
        (&raw mut (*this).traits_).write(<std_regex_traits_char_>::default());
        (&raw mut (*this).automaton_).write(
            <std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>::default(),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton_));
            }
        });
        {
            temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_59 = std::slice::from_raw_parts(
                        s,
                        (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_59),
                    flags,
                )
            }
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_char__std_regex_traits_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton_));
            }
        });
    }
    pub unsafe fn mark_count(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        return if {
            let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ =
                &(*this).automaton_;
            operator_ne_16(LvalueRef::bind(_p), std::ptr::null_mut())
        } {
            (   ( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton_ ) , ) ) . subexpressions as u32   ) . wrapping_sub ( 1_u32 )
        } else {
            0_u32
        };
    }
    pub unsafe fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>
    {
        let this = this.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        return LvalueRef::bind(&(*this).automaton_);
    }
    unsafe fn compile(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut flags: std_regex_constants_syntax_option_type,
    ) {
        let this = this.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        object!(
            compiler,
            std___cpp2rust_regex_compiler_std_regex_traits_char__::constructor_1(
                LvalueRef::bind(s),
                flags,
                LvalueRef::bind(&(*this).traits_)
            )
        );
        assign!((*this).automaton_ = compiler.automaton);
        (*this).flags_ = flags;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    flags_: std_regex_constants_syntax_option_type,
    traits_: std_regex_traits_wchar_t_,
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___,
}
impl std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton_));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).automaton_));
            }
        });
    }
    pub unsafe fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>
    {
        let this = this.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        return LvalueRef::bind(&(*this).automaton_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match_const_char_ptr_ {
    pub first: *const libc::c_char,
    pub second: *const libc::c_char,
    pub matched: bool,
}
impl std_sub_match_const_char_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            std_sub_match_const_char_ptr_ {
                first: std::ptr::null(),
                second: std::ptr::null(),
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match_const_wchar_t_ptr_ {
    pub first: *const i32,
    pub second: *const i32,
    pub matched: bool,
}
impl std_sub_match_const_wchar_t_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_wchar_t_ptr_ {
    fn default() -> Self {
        unsafe {
            std_sub_match_const_wchar_t_ptr_ {
                first: std::ptr::null(),
                second: std::ptr::null(),
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub first: RandomAccessIterator<libc::c_char>,
    pub second: RandomAccessIterator<libc::c_char>,
    pub matched: bool,
}
impl std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).first).write(RandomAccessIterator::default());
        (&raw mut (*this).second).write(RandomAccessIterator::default());
        (&raw mut (*this).matched).write(false);
    }
    pub unsafe fn length(this: LvalueRef<Const<Self>>) -> isize {
        let this =  this.as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        {
            temporary!(__tmp_60: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            return if (*this).matched {
                {
                    temporary!(
                        __tmp_60,
                        Constructor::construct(
                            &raw mut __tmp_60,
                            ((&(*this).first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_61,
                        Constructor::construct(
                            &raw mut __tmp_61,
                            ((&(*this).second).bind_lvalue_const(),)
                        )
                    );
                    distance_105(
                        ParameterObject::bind(&mut __tmp_60),
                        ParameterObject::bind(&mut __tmp_61),
                    )
                }
            } else {
                0_isize
            };
        };
    }
    pub unsafe fn str(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this =  this.as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        {
            temporary!(__tmp_62: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_63: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            if (*this).matched {
                {
                    temporary!(
                        __tmp_62,
                        Constructor::construct(
                            &raw mut __tmp_62,
                            ((&(*this).first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_63,
                        Constructor::construct(
                            &raw mut __tmp_63,
                            ((&(*this).second).bind_lvalue_const(),)
                        )
                    );
                    temporary!(__tmp_64 = CxxAllocator::zero_init());
                    basic_string_construct_72(
                        __return,
                        ParameterObject::bind(&mut __tmp_62),
                        ParameterObject::bind(&mut __tmp_63),
                        LvalueRef::bind(&mut __tmp_64),
                    )
                };
            } else {
                (__return).write(vec![0]);
            }
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    begin_: *const libc::c_char,
    end_: *const libc::c_char,
    regex_: *const std_basic_regex_char__std_regex_traits_char__,
    flags_: std_regex_constants_match_flag_type,
    match__: std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
}
impl std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let this = this.as_ptr()
            as *const std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        return LvalueRef::bind(&(*this).match__);
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        if ! ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
}
        let previous : *const libc::c_char = ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . second ;
        let mut start: *const libc::c_char = previous;
        if   ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . first ) == ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . second )   { if   ( start ) == ( ( * this ) . end_ )   { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if   { let _last: *const libc::c_char  = ( * this ) . end_ ; let _results: *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_41 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_41 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_106 ( start , _last , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   { std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} start .prefix_inc() ;
}
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_44(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        if {
            let _last: *const libc::c_char = (*this).end_;
            let _results: *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  = & mut ( * this ) . match__ ;
            let _re: *const std_basic_regex_char__std_regex_traits_char__ = &(*(*this).regex_);
            let _flags: std_regex_constants_match_flag_type = (*this).flags_;
            regex_search_106(
                start,
                _last,
                LvalueRef::bind(_results),
                LvalueRef::bind(_re),
                _flags,
            )
        } {
            std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                LvalueRef::bind(this),
                previous,
            );
        } else {
            (*this).regex_ = std::ptr::null();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__,
        mut _a0: i32,
    ) {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        let old: *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ =
            __return as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::operator_inc_8(
            LvalueRef::bind(&raw mut (*this)),
        );
        _returned_old.release();
        return;
    }
    unsafe fn extend_prefix(this: LvalueRef<Self>, mut previous: *const libc::c_char) {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        (*this).match__.prefix_.first = previous;
        (*this).match__.prefix_.matched =
            ((*this).match__.prefix_.first) != ((*this).match__.prefix_.second);
        (*this).match__.begin_ = (*this).begin_;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).regex_).write((*_a0).regex_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).match__));
            }
        });
    }
}
impl IteratorTraits for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Pointer =
        *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Reference = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    begin_: *const i32,
    end_: *const i32,
    regex_: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__,
    flags_: std_regex_constants_match_flag_type,
    match__: std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
}
impl std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let this = this.as_ptr()
            as *const std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        return LvalueRef::bind(&(*this).match__);
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        if ! ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
}
        let previous : *const i32 = ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . second ;
        let mut start: *const i32 = previous;
        if   ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . first ) == ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . second )   { if   ( start ) == ( ( * this ) . end_ )   { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if   { let _last: *const i32  = ( * this ) . end_ ; let _results: *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_41 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_41 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_107 ( start , _last , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   { std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} start .prefix_inc() ;
}
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_44(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        if {
            let _last: *const i32 = (*this).end_;
            let _results: *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  = & mut ( * this ) . match__ ;
            let _re: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__ =
                &(*(*this).regex_);
            let _flags: std_regex_constants_match_flag_type = (*this).flags_;
            regex_search_107(
                start,
                _last,
                LvalueRef::bind(_results),
                LvalueRef::bind(_re),
                _flags,
            )
        } {
            std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
        } else {
            (*this).regex_ = std::ptr::null();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__,
        mut _a0: i32,
    ) {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        let old: *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ =
            __return
                as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::operator_inc_8(
            LvalueRef::bind(&raw mut (*this)),
        );
        _returned_old.release();
        return;
    }
    unsafe fn extend_prefix(this: LvalueRef<Self>, mut previous: *const i32) {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        (*this).match__.prefix_.first = previous;
        (*this).match__.prefix_.matched =
            ((*this).match__.prefix_.first) != ((*this).match__.prefix_.second);
        (*this).match__.begin_ = (*this).begin_;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).regex_).write((*_a0).regex_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).match__));
            }
        });
    }
}
impl IteratorTraits for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___;
    type Pointer = *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ ;
    type Reference = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { begin_ : RandomAccessIterator<libc::c_char> , end_ : RandomAccessIterator<libc::c_char> , regex_ : *const std_basic_regex_char__std_regex_traits_char__ , flags_ : std_regex_constants_match_flag_type , match__ : std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ , }
impl std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let this =  this.as_ptr() as *const std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; return LvalueRef ::bind ( & ( * this ) . match__ ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > { let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; if ! ( ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
} object!(previous,  RandomAccessIterator<libc::c_char>  , |previous| Constructor::construct( previous , ((& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . second ).bind_lvalue_const(),)) ); ;
;
object!(start,  RandomAccessIterator<libc::c_char>  , |start| Constructor::construct( start , ((& previous ).bind_lvalue_const(),)) ); ;
;
if Cpp17EqualityComparable::is_equal((& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . first ).bind_lvalue_const(), (& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . second ).bind_lvalue_const()) { if Cpp17EqualityComparable::is_equal((& mut start ).bind_lvalue_const(), (& mut ( * this ) . end_ ).bind_lvalue_const()) { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if { temporary!(__tmp_65: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_66: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_65, Constructor::construct( &raw mut __tmp_65 , ((& mut start ).bind_lvalue_const(),)) ); temporary!(__tmp_66, Constructor::construct( &raw mut __tmp_66 , ((& mut ( * this ) . end_ ).bind_lvalue_const(),)) ); let _results: *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_41 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_41 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_108 ( ParameterObject::bind(& mut __tmp_65) , ParameterObject::bind(& mut __tmp_66) , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   } { { temporary!(__tmp_67: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_67, Constructor::construct( &raw mut __tmp_67 , ((& previous ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_67) , ) }   } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} PrefixIncrement::prefix_increment((& mut start ).bind_lvalue()).as_ptr() ;
} ( { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitor_assign_44 ( LvalueRef ::bind ( _a ) ,  128 as std_regex_constants_match_flag_type   , ) } ) ;
if { temporary!(__tmp_68: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_69: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_68, Constructor::construct( &raw mut __tmp_68 , ((& mut start ).bind_lvalue_const(),)) ); temporary!(__tmp_69, Constructor::construct( &raw mut __tmp_69 , ((& mut ( * this ) . end_ ).bind_lvalue_const(),)) ); let _results: *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; regex_search_108 ( ParameterObject::bind(& mut __tmp_68) , ParameterObject::bind(& mut __tmp_69) , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   } { { temporary!(__tmp_70: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_70, Constructor::construct( &raw mut __tmp_70 , ((& previous ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_70) , ) }   } ;
} else { ( * this ) . regex_ = std::ptr::null() ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , __return: *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ , mut _a0 : i32 , ) { let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; let old: *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  = __return as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ ; __return .write ( ( * this ) .clone() ) ;
; let _returned_old = ::libcc2rs::ReturnGuard::new({ let __object = __return; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0))); } }) ;
;
std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
_returned_old.release(); return ;
;
} unsafe fn extend_prefix ( this: LvalueRef<Self> , previous : ParameterObject<RandomAccessIterator<libc::c_char> > , ) { let previous =  previous.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; CopyAssignable::copy_assign((& mut ( * this ) . match__ . prefix_ . first ).bind_lvalue(), (previous ).bind_lvalue_const()).as_ptr() ;
( * this ) . match__ . prefix_ . matched = NotEqualComparable::is_not_equal((& mut ( * this ) . match__ . prefix_ . first ).bind_lvalue_const(), (& mut ( * this ) . match__ . prefix_ . second ).bind_lvalue_const()) ;
CopyAssignable::copy_assign((& mut ( * this ) . match__ . begin_ ).bind_lvalue(), (& mut ( * this ) . begin_ ).bind_lvalue_const()).as_ptr() ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).begin_ , ((& mut ( * _a0 ) . begin_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).end_ , ((& mut ( * _a0 ) . end_ ).bind_rvalue(),)) ;
(&raw mut (*this).regex_).write(( * _a0 ) . regex_ ); (&raw mut (*this).flags_).write(( * _a0 ) . flags_ ); std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).match__));
 } }); } }
impl IteratorTraits for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type DifferenceType = isize ; type ValueType = std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Pointer = *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Reference = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn __cpp2rust_regex_run_109(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let results =  results.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ =
            (std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(LvalueRef::bind(
                &raw const (*re),
            )))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        operator_eq_14(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ ) ) ;
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_71: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_72: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor, ParameterObject::bind(temporary!(__tmp_71, Constructor::construct( &raw mut __tmp_71 , ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_72, Constructor::construct( &raw mut __tmp_72 , ((last ).bind_lvalue_const(),)) )) , LvalueRef::bind(automaton ), flags )  });
    if !(if whole {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_ ( LvalueRef::bind(&raw mut executor ) , )
    } else {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::search ( LvalueRef::bind(&raw mut executor ) , )
    }) {
        {
            temporary!(__tmp_73: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_74: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_73,
                    Constructor::construct(&raw mut __tmp_73, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_74,
                    Constructor::construct(&raw mut __tmp_74, ((last).bind_lvalue_const(),))
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_73) , ParameterObject::bind(& mut __tmp_74) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_75: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_75,
                Constructor::construct(&raw mut __tmp_75, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_76,
                Constructor::construct(&raw mut __tmp_76, ((last).bind_lvalue_const(),))
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_75) , ParameterObject::bind(& mut __tmp_76) , ( * automaton ) . subexpressions , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_78: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_77: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.first).bind_lvalue(),
                            (temporary!(__tmp_77, {
                                temporary!(
                                    __tmp_78,
                                    Constructor::construct(
                                        &raw mut __tmp_78,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_110(
                                    &raw mut __tmp_77,
                                    ParameterObject::bind(&mut __tmp_78),
                                    (*(executor.results).element(i)).first as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_ptr()
                    };
                    {
                        temporary!(__tmp_80: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_79: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.second).bind_lvalue(),
                            (temporary!(__tmp_79, {
                                temporary!(
                                    __tmp_80,
                                    Constructor::construct(
                                        &raw mut __tmp_80,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_110(
                                    &raw mut __tmp_79,
                                    ParameterObject::bind(&mut __tmp_80),
                                    (*(executor.results).element(i)).second as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_ptr()
                    };
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = (match_).clone();
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.first).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.second).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
    } else {
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.first).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.second).bind_lvalue(),
            (&mut (*((*results).matches_).element(0_usize)).first).bind_lvalue_const(),
        )
        .as_ptr();
        (*results).prefix_.matched = NotEqualComparable::is_not_equal(
            (&mut (*results).prefix_.first).bind_lvalue_const(),
            (&mut (*results).prefix_.second).bind_lvalue_const(),
        );
        CopyAssignable::copy_assign(
            (&mut (*results).suffix_.first).bind_lvalue(),
            (&mut (*((*results).matches_).element(0_usize)).second).bind_lvalue_const(),
        )
        .as_ptr();
        (*results).suffix_.matched = NotEqualComparable::is_not_equal(
            (&mut (*results).suffix_.first).bind_lvalue_const(),
            (&mut (*results).suffix_.second).bind_lvalue_const(),
        );
    }
    return true;
}
pub unsafe fn __cpp2rust_regex_run_111(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results = results.as_ptr()
        as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ =
            (std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(LvalueRef::bind(
                &raw const (*re),
            )))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        operator_eq_14(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ ) ) ;
    object!(
        executor,
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::constructor_1(
            first,
            last,
            LvalueRef::bind(automaton),
            flags
        )
    );
    if !(if whole {
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_(
            LvalueRef::bind(&raw mut executor),
        )
    } else {
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::search(
            LvalueRef::bind(&raw mut executor),
        )
    }) {
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
            LvalueRef::bind(&raw mut (*results)),
            first,
            last,
            0_usize,
        );
        return false;
    }
    std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
        LvalueRef::bind(&raw mut (*results)),
        first,
        last,
        (*automaton).subexpressions,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    let mut match_: std_sub_match_const_char_ptr_ =
                        <std_sub_match_const_char_ptr_>::default();
                    match_.first = next_112(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_112(first, (*(executor.results).element(i)).second as isize);
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = match_;
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        (*results).prefix_.first = first;
        (*results).prefix_.second = first;
    } else {
        (*results).prefix_.first = first;
        (*results).prefix_.second = (*((*results).matches_).element(0_usize)).first;
        (*results).prefix_.matched = ((*results).prefix_.first) != ((*results).prefix_.second);
        (*results).suffix_.first = (*((*results).matches_).element(0_usize)).second;
        (*results).suffix_.matched = ((*results).suffix_.first) != ((*results).suffix_.second);
    }
    return true;
}
pub unsafe fn __cpp2rust_regex_run_113(
    mut first: *const i32,
    mut last: *const i32,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results =  results.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
    let re = re.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ =
            (std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton(
                LvalueRef::bind(&raw const (*re)),
            ))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        operator_eq_15(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ ) ) ;
    object!(
        executor,
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::constructor_1(
            first,
            last,
            LvalueRef::bind(automaton),
            flags
        )
    );
    if !(if whole {
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_(
            LvalueRef::bind(&raw mut executor),
        )
    } else {
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::search(
            LvalueRef::bind(&raw mut executor),
        )
    }) {
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset ( LvalueRef::bind(&raw mut ( * results ) ) , first , last , 0_usize , ) ;
        return false;
    }
    std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset(
        LvalueRef::bind(&raw mut (*results)),
        first,
        last,
        (*automaton).subexpressions,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    let mut match_: std_sub_match_const_wchar_t_ptr_ =
                        <std_sub_match_const_wchar_t_ptr_>::default();
                    match_.first = next_114(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_114(first, (*(executor.results).element(i)).second as isize);
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = match_;
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        (*results).prefix_.first = first;
        (*results).prefix_.second = first;
    } else {
        (*results).prefix_.first = first;
        (*results).prefix_.second = (*((*results).matches_).element(0_usize)).first;
        (*results).prefix_.matched = ((*results).prefix_.first) != ((*results).prefix_.second);
        (*results).suffix_.first = (*((*results).matches_).element(0_usize)).second;
        (*results).suffix_.matched = ((*results).suffix_.first) != ((*results).suffix_.second);
    }
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    ready_: bool,
    begin_: *const libc::c_char,
    matches_: CxxVector<std_sub_match_const_char_ptr_>,
    prefix_: std_sub_match_const_char_ptr_,
    suffix_: std_sub_match_const_char_ptr_,
    unmatched_: std_sub_match_const_char_ptr_,
}
impl std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_char_ptr_>> {
        let this =  this.as_ptr() as *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  ;
        return LvalueRef::bind(if (i) < (((*this).matches_).size()) {
            &(*((*this).matches_).element(i)) as *const std_sub_match_const_char_ptr_
        } else {
            &(*this).unmatched_ as *const std_sub_match_const_char_ptr_
        });
    }
    unsafe fn reset(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        mut count: usize,
    ) {
        let this = this.as_ptr()
            as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
        (*this).ready_ = true;
        (*this).begin_ = first;
        (*this).unmatched_.first = last;
        (*this).unmatched_.second = last;
        (*this).unmatched_.matched = false;
        CxxVector::assign_fill(
            (&mut (*this).matches_).bind_lvalue(),
            count,
            (&mut (*this).unmatched_).bind_lvalue_const(),
        );
        (*this).prefix_ = (*this).unmatched_;
        (*this).suffix_ = (*this).unmatched_;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
        (&raw mut (*this).ready_).write((*_a0).ready_);
        (&raw mut (*this).begin_).write((*_a0).begin_);
        Constructor::construct(
            &raw mut (*this).matches_,
            ((&mut (*_a0).matches_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matches_));
            }
        });
        (&raw mut (*this).prefix_).write((*_a0).prefix_);
        (&raw mut (*this).suffix_).write((*_a0).suffix_);
        (&raw mut (*this).unmatched_).write((*_a0).unmatched_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    ready_: bool,
    begin_: *const i32,
    matches_: CxxVector<std_sub_match_const_wchar_t_ptr_>,
    prefix_: std_sub_match_const_wchar_t_ptr_,
    suffix_: std_sub_match_const_wchar_t_ptr_,
    unmatched_: std_sub_match_const_wchar_t_ptr_,
}
impl std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>> {
        let this =  this.as_ptr() as *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        return LvalueRef::bind(if (i) < (((*this).matches_).size()) {
            &(*((*this).matches_).element(i)) as *const std_sub_match_const_wchar_t_ptr_
        } else {
            &(*this).unmatched_ as *const std_sub_match_const_wchar_t_ptr_
        });
    }
    unsafe fn reset(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
        mut count: usize,
    ) {
        let this =  this.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        (*this).ready_ = true;
        (*this).begin_ = first;
        (*this).unmatched_.first = last;
        (*this).unmatched_.second = last;
        (*this).unmatched_.matched = false;
        CxxVector::assign_fill(
            (&mut (*this).matches_).bind_lvalue(),
            count,
            (&mut (*this).unmatched_).bind_lvalue_const(),
        );
        (*this).prefix_ = (*this).unmatched_;
        (*this).suffix_ = (*this).unmatched_;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        (&raw mut (*this).ready_).write((*_a0).ready_);
        (&raw mut (*this).begin_).write((*_a0).begin_);
        Constructor::construct(
            &raw mut (*this).matches_,
            ((&mut (*_a0).matches_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matches_));
            }
        });
        (&raw mut (*this).prefix_).write((*_a0).prefix_);
        (&raw mut (*this).suffix_).write((*_a0).suffix_);
        (&raw mut (*this).unmatched_).write((*_a0).unmatched_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____
{
    ready_: bool,
    begin_: RandomAccessIterator<libc::c_char>,
    matches_: CxxVector<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    prefix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    suffix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    unmatched_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
}
impl std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).ready_).write(false ); (&raw mut (*this).begin_).write(RandomAccessIterator::default() ); Constructor::construct( &raw mut (*this).matches_ , ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matches_));
 } }); std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(&raw mut (*this).prefix_) ;
std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(&raw mut (*this).suffix_) ;
std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(&raw mut (*this).unmatched_) ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return (( * this ) . matches_ ).size() ;
} pub unsafe fn length ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> isize { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::length ( LvalueRef::bind(&raw const ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const (   * this   ) ) , i , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) ) , ) ;
} pub unsafe fn position ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> isize { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; { temporary!(__tmp_81: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_82: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return   { temporary!(__tmp_81, Constructor::construct( &raw mut __tmp_81 , ((& ( * this ) . begin_ ).bind_lvalue_const(),)) ); temporary!(__tmp_82, Constructor::construct( &raw mut __tmp_82 , ((& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const (   * this   ) ) , i , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . first ).bind_lvalue_const(),)) ); distance_105 ( ParameterObject::bind(& mut __tmp_81) , ParameterObject::bind(& mut __tmp_82) , ) }   } ;
} pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return LvalueRef ::bind ( if   ( i ) < ( (( * this ) . matches_ ).size() )   {   & (*(( * this ) . matches_ ).element( i  )) as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } else {   & ( * this ) . unmatched_ as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } ) ;
} pub unsafe fn prefix ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return LvalueRef ::bind ( & ( * this ) . prefix_ ) ;
} pub unsafe fn suffix ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return LvalueRef ::bind ( & ( * this ) . suffix_ ) ;
} unsafe fn reset ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<libc::c_char> > , last : ParameterObject<RandomAccessIterator<libc::c_char> > , mut count : usize , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; ( * this ) . ready_ = true ;
CopyAssignable::copy_assign((& mut ( * this ) . begin_ ).bind_lvalue(), (first ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . unmatched_ . first ).bind_lvalue(), (last ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . unmatched_ . second ).bind_lvalue(), (last ).bind_lvalue_const()).as_ptr() ;
( * this ) . unmatched_ . matched = false ;
CxxVector::assign_fill((& mut ( * this ) . matches_ ).bind_lvalue(),  count  , (& mut ( * this ) . unmatched_ ).bind_lvalue_const()) ;
( * this ) . prefix_ = (( * this ) . unmatched_ ).clone() ;
( * this ) . suffix_ = (( * this ) . unmatched_ ).clone() ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; (&raw mut (*this).ready_).write(( * _a0 ) . ready_ ); Constructor::construct( &raw mut (*this).begin_ , ((& mut ( * _a0 ) . begin_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).matches_ , ((& mut ( * _a0 ) . matches_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).matches_));
 } }); (&raw mut (*this).prefix_).write(( * _a0 ) . prefix_ .clone() ); (&raw mut (*this).suffix_).write(( * _a0 ) . suffix_ .clone() ); (&raw mut (*this).unmatched_).write(( * _a0 ) . unmatched_ .clone() ); } }
pub type std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture
{
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn default() -> Self { unsafe { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { first : 0_i64 , second : 0_i64 , matched : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { pub kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , pub id : i64 , pub current : i64 , pub position : i64 , pub count : i32 , pub flag : bool , }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub results : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , automaton_ : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ , first_ : RandomAccessIterator<libc::c_char> , text_ : Vec<libc::c_char> , begin_ : i64 , end_ : i64 , current_ : i64 , captures_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , flags_ : std_regex_constants_match_flag_type , whole_ : bool , found_ : bool , longest_ : i64 , repeat_position_ : CxxVector<i64> , repeat_count_ : CxxVector<i32> , frames_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> , }
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<libc::c_char> >, last: ParameterObject<RandomAccessIterator<libc::c_char> >, automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__ >>, mut flags: std_regex_constants_match_flag_type , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let automaton =  automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__  ; { temporary!(__tmp_83: CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> = ZeroInitialization::zero_init());  { temporary!(__tmp_83 = CxxAllocator::zero_init() ); throwing_vector_construct_115 ( &raw mut (*this).results , ( * automaton ) . subexpressions , LvalueRef ::bind ( & mut __tmp_83 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
 } }); (&raw mut (*this).automaton_).write(automaton ); Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).text_).write(vec![0] ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
 } }); (&raw mut (*this).begin_).write(0_i64 ); { temporary!(__tmp_84: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_85: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());(&raw mut (*this).end_).write(  ( { temporary!(__tmp_84, Constructor::construct( &raw mut __tmp_84 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_85, Constructor::construct( &raw mut __tmp_85 , ((last ).bind_lvalue_const(),)) ); distance_105 ( ParameterObject::bind(& mut __tmp_84) , ParameterObject::bind(& mut __tmp_85) , ) } ) as i64   ); } (&raw mut (*this).current_).write(0_i64 ); { temporary!(__tmp_86: CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> = ZeroInitialization::zero_init());  { temporary!(__tmp_86 = CxxAllocator::zero_init() ); throwing_vector_construct_115 ( &raw mut (*this).captures_ , ( * automaton ) . subexpressions , LvalueRef ::bind ( & mut __tmp_86 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
 } }); (&raw mut (*this).flags_).write(flags ); (&raw mut (*this).whole_).write(false ); (&raw mut (*this).found_).write(false ); (&raw mut (*this).longest_).write(  - 1_i32 as i64   ); { temporary!(__tmp_87: CxxAllocator<i64> = ZeroInitialization::zero_init());  { temporary!(__tmp_87 = CxxAllocator::zero_init() ); throwing_vector_construct_116 ( &raw mut (*this).repeat_position_ , (( * automaton ) . states ).size() , LvalueRef ::bind ( & mut __tmp_87 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).repeat_position_));
 } }); { temporary!(__tmp_88: CxxAllocator<i32> = ZeroInitialization::zero_init());  { temporary!(__tmp_88 = CxxAllocator::zero_init() ); throwing_vector_construct_117 ( &raw mut (*this).repeat_count_ , (( * automaton ) . states ).size() , LvalueRef ::bind ( & mut __tmp_88 ) , ) }   } ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).repeat_count_));
 } }); Constructor::construct( &raw mut (*this).frames_ , ()) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
 } }); if   (   (   { let _a: std_regex_constants_match_flag_type  = flags ; operator_bitand_40 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   {   { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitand_assign_43 ( LvalueRef ::bind ( _a ) ,   { let _a: std_regex_constants_match_flag_type  =     { let _a: std_regex_constants_match_flag_type  =  1 as std_regex_constants_match_flag_type   ; operator_bitor_41 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }     ; operator_bitnot_42 ( _a , ) }   , ) }   ;
} { temporary!(__tmp_89: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_89, Constructor::construct( &raw mut __tmp_89 , ((last ).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_89) , RandomAccessIteratorTag , ) }   } ;
} pub unsafe fn match_ ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; ( * this ) . whole_ = true ;
return std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) ;
} pub unsafe fn search ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) { return true ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} ( { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitor_assign_44 ( LvalueRef ::bind ( _a ) ,  128 as std_regex_constants_match_flag_type   , ) } ) ;
'loop_: while   ( ( * this ) . begin_ ) != ( ( * this ) . end_ )   { ( * this ) . begin_ .prefix_inc() ;
if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) { return true ;
} } return false ;
} unsafe fn load_4 ( this: LvalueRef<Self> , _a0 : ParameterObject<RandomAccessIterator<libc::c_char> > , mut _a1 : RandomAccessIteratorTag , ) { let _a0 =  _a0.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; } unsafe fn at_6 ( this: LvalueRef<Const<Self>> , mut position : i64 , mut _a1 : RandomAccessIteratorTag , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return   * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(  position as isize   )).bind_lvalue_const()).as_ptr()   ;
} unsafe fn at_8 ( this: LvalueRef<Const<Self>> , mut position : i64 , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_6 ( LvalueRef::bind(this ) , position , RandomAccessIteratorTag , ) ;
} unsafe fn previous ( this: LvalueRef<Const<Self>> , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) > ( 0_i64 )   { return   { let _position: i64  =   ( ( * this ) . current_ ) - ( 1_i64 )   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   ;
} object!(it,  RandomAccessIterator<libc::c_char>  , |it| Constructor::construct( it , ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut it ).bind_lvalue()).as_ptr() ;
return   * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *const libc::c_char )   ;
} unsafe fn run ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; ( * this ) . current_ = ( * this ) . begin_ ;
( * this ) . found_ = false ;
( * this ) . longest_ =   - 1_i32 as i64   ;
CopyAssignable::copy_assign((& mut ( * this ) . captures_ ).bind_lvalue(), (& mut ( * this ) . results ).bind_lvalue_const()).as_ptr() ;
std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::visit ( LvalueRef::bind(this ) , start , ) ;
return ( * this ) . found_ ;
} unsafe fn visit ( this: LvalueRef<Self> , mut id : i64 , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let base : usize = (( * this ) . frames_ ).size() ;
;
;
'loop_: while true { 'loop_: while   ( id ) >= ( 0_i64 )   { id = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::step ( LvalueRef::bind(this ) , id , ) ;
} if   ( (( * this ) . frames_ ).size() ) == ( base )   { ;
return ;
;
} let last : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame =  *(( * this ) . frames_ ).back()  ;
;
;
CxxVector::pop_back((& mut ( * this ) . frames_ ).bind_lvalue()) ;
( * this ) . current_ = last . current ;
id = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::resume ( LvalueRef::bind(this ) , LvalueRef ::bind ( & last ) , ) ;
} } unsafe fn push ( this: LvalueRef<Self> , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , mut id : i64 , mut position : i64 , mut count : i32 , mut flag : bool , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let mut f : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame = <std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >::default() ;
;
;
f . kind = kind ;
f . id = id ;
f . current = ( * this ) . current_ ;
f . position = position ;
f . count = count ;
f . flag = flag ;
CxxVector::push_back((& mut ( * this ) . frames_ ).bind_lvalue(),  f  ) ;
} unsafe fn step ( this: LvalueRef<Self> , mut id : i64 , ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let state : std___cpp2rust_regex_state =  *(( * ( * this ) . automaton_ ) . states ).element(   id as usize    )  ;
;
;
'switch: { match { state . opcode  } { __v if __v == std___cpp2rust_regex_opcode_match  => { if (   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   ) || ( ! (   { let __object = &raw const (*(( * ( * this ) . automaton_ ) . matchers ).element( state . index  )) ; let _c: libc::c_char  =   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , ) }   ; let _traits: *const std_regex_traits_char_  = & ( * ( * this ) . automaton_ ) . traits ; std___cpp2rust_regex_matcher_std_regex_traits_char__::matches ( LvalueRef::bind(__object) , _c , LvalueRef ::bind ( _traits ) , ) }   ) ) { return   - 1_i32 as i64   ;
} ( * this ) . current_ .prefix_inc() ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_repeat  => { if state . negated { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
return state . next ;
} return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat , ) { state . alt } else { state . next } ;
}, __v if __v == std___cpp2rust_regex_opcode_alternative  => { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
return state . alt ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_begin  => {   { let __object = this ; let _id: i64  =   state . index as i64   ; let _position: i64  = (*(( * this ) . captures_ ).element( state . index  )) . first ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin , _id , _position , 0 , false , ) }   ;
(*(( * this ) . captures_ ).element( state . index  )) . first = ( * this ) . current_ ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_end  => {   { let __object = this ; let _id: i64  =   state . index as i64   ; let _position: i64  = (*(( * this ) . captures_ ).element( state . index  )) . second ; let _flag: bool  = (*(( * this ) . captures_ ).element( state . index  )) . matched ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end , _id , _position , 0 , _flag , ) }   ;
(*(( * this ) . captures_ ).element( state . index  )) . second = ( * this ) . current_ ;
(*(( * this ) . captures_ ).element( state . index  )) . matched = true ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_line_begin  => { return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_line_end  => { return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_word_boundary  => { return if   (   std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_lookahead  => { return if   (   std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_backref  => { return if   { let __object = this ; let _group: *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , ) }   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_accept  => { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::accept ( LvalueRef::bind(this ) , ) ;
return   - 1_i32 as i64   ;
}, _ => { return state . next ;
}, } } ;
panic!("ub: non-void function does not return a value") } unsafe fn resume ( this: LvalueRef<Self> , last: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>, ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let last =  last.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ; 'switch: { match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, } } ;
panic!("ub: non-void function does not return a value") } unsafe fn may_repeat ( this: LvalueRef<Self> , mut id : i64 , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let position : i64 =  *(( * this ) . repeat_position_ ).element(   id as usize    )  ;
;
;
let count : i32 =  *(( * this ) . repeat_count_ ).element(   id as usize    )  ;
;
;
let moved : bool = (   ( count ) == ( 0 )   ) || (   ( position ) != ( ( * this ) . current_ )   ) ;
;
;
if ( ! ( moved ) ) && (   ( count ) >= ( 2 )   ) { return false ;
} std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , kind , id , position , count , false , ) ;
(*(( * this ) . repeat_position_ ).element(   id as usize    )) = ( * this ) . current_ ;
(*(( * this ) . repeat_count_ ).element(   id as usize    )) = if moved { 1 } else {   ( count ) + ( 1 )   } ;
return true ;
} unsafe fn match_back_reference ( this: LvalueRef<Self> , group: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>, ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let group =  group.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ; if ! ( ( * group ) . matched ) { return false ;
} let length : i64 =   ( ( * group ) . second ) - ( ( * group ) . first )   ;
;
;
if   ( length ) > (   ( ( * this ) . end_ ) - ( ( * this ) . current_ )   )   { return false ;
} let icase : bool =   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ;
;
;
{ let mut i : i64 = 0_i64 ;
;
;
'loop_: while   ( i ) < ( length )   { 'for_body: { let a : libc::c_char = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) ,   ( ( * group ) . first ) + ( i )   , ) ;
;
;
let b : libc::c_char =   { let _position: i64  =   ( ( * this ) . current_ ) + ( i )   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , ) }   ;
;
;
if if icase {   (   std_regex_traits_char_::translate_nocase ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , a , ) as i32   ) != (   std_regex_traits_char_::translate_nocase ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , b , ) as i32   )   } else {   (   a as i32   ) != (   b as i32   )   } { return false ;
} } i .prefix_inc() ;
} } ( * this ) . current_ += length ;
return true ;
} unsafe fn accept ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   ( ( * this ) . whole_ ) && (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { ;
return ;
;
} ( * this ) . found_ = true ;
if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} else if   ( ( * this ) . longest_ ) < ( ( * this ) . current_ )   { ( * this ) . longest_ = ( * this ) . current_ ;
CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} } unsafe fn look_ahead ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; object!(results_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |results_before| Constructor::construct( results_before , ((& mut ( * this ) . results ).bind_lvalue_const(),)) ); ;
;
object!(captures_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |captures_before| Constructor::construct( captures_before , ((& mut ( * this ) . captures_ ).bind_lvalue_const(),)) ); ;
;
object!(repeat_position,  CxxVector<i64>  , |repeat_position| { temporary!(__tmp_90: CxxAllocator<i64> = ZeroInitialization::zero_init());  { temporary!(__tmp_90 = CxxAllocator::zero_init() ); throwing_vector_construct_116 ( repeat_position , (( * this ) . repeat_position_ ).size() , LvalueRef ::bind ( & mut __tmp_90 ) , ) }    }); ;
;
object!(repeat_count,  CxxVector<i32>  , |repeat_count| { temporary!(__tmp_91: CxxAllocator<i32> = ZeroInitialization::zero_init());  { temporary!(__tmp_91 = CxxAllocator::zero_init() ); throwing_vector_construct_117 ( repeat_count , (( * this ) . repeat_count_ ).size() , LvalueRef ::bind ( & mut __tmp_91 ) , ) }    }); ;
;
object!(repeat_position_before,  CxxVector<i64>  , |repeat_position_before| Constructor::construct( repeat_position_before , ((& mut ( * this ) . repeat_position_ ).bind_lvalue_const(),)) ); ;
;
object!(repeat_count_before,  CxxVector<i32>  , |repeat_count_before| Constructor::construct( repeat_count_before , ((& mut ( * this ) . repeat_count_ ).bind_lvalue_const(),)) ); ;
;
let begin : i64 = ( * this ) . begin_ ;
;
;
let current : i64 = ( * this ) . current_ ;
;
;
let longest : i64 = ( * this ) . longest_ ;
;
;
let whole : bool = ( * this ) . whole_ ;
;
;
let found : bool = ( * this ) . found_ ;
;
;
( * this ) . begin_ = ( * this ) . current_ ;
( * this ) . whole_ = false ;
CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_position_ ).bind_lvalue(), (& repeat_position ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_count_ ).bind_lvalue(), (& repeat_count ).bind_lvalue_const()).as_ptr() ;
let matches : bool = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , start , ) ;
;
;
CopyAssignable::copy_assign((& mut ( * this ) . captures_ ).bind_lvalue(), (& captures_before ).bind_lvalue_const()).as_ptr() ;
if matches { { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( (( * this ) . results ).size() )   { 'for_body: { if (*(( * this ) . results ).element( i  )) . matched { (*(( * this ) . captures_ ).element( i  )) =  *(( * this ) . results ).element( i  )  ;
} } i .prefix_inc() ;
} } } CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& results_before ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_position_ ).bind_lvalue(), (& repeat_position_before ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_count_ ).bind_lvalue(), (& repeat_count_before ).bind_lvalue_const()).as_ptr() ;
( * this ) . begin_ = begin ;
( * this ) . current_ = current ;
( * this ) . longest_ = longest ;
( * this ) . whole_ = whole ;
( * this ) . found_ = found ;
return matches ;
} unsafe fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) && (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) ;
} unsafe fn ends_line ( mut c : libc::c_char , ) -> bool { return (   (   c as i32   ) == (   ( '\n' as libc::c_char ) as i32   )   ) || (   (   c as i32   ) == (   ( '\r' as libc::c_char ) as i32   )   ) ;
} unsafe fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   { if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   { return true ;
} } return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) , ) ) ;
} unsafe fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   { return   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   ;
} return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   , ) ) ;
} unsafe fn is_word ( this: LvalueRef<Const<Self>> , mut c : libc::c_char , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let name : [ libc::c_char ; 1] = [   ( 'w' as libc::c_char ) as libc::c_char   , ] ;
;
;
return   { let __object = &raw const ( * ( * this ) . automaton_ ) . traits ; let _mask: u32  =   { let _first: *const libc::c_char  = name .as_ptr() ; let _last: *const libc::c_char  = name .as_ptr() . offset ( ( 1 ) as isize ) ; std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , _first , _last , false , ) }   ; std_regex_traits_char_::isctype ( LvalueRef::bind(__object) , c , _mask , ) }   ;
} unsafe fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { return false ;
} let left : bool = (   (   ( ( * this ) . current_ ) != ( ( * this ) . begin_ )   ) || (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_40 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) && (   { let __object = this ; let _c: libc::c_char  = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
let right : bool = (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   ) && (   { let __object = this ; let _c: libc::c_char  =   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
return   (   left as i32   ) != (   right as i32   )   ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).results , ((& mut ( * _a0 ) . results ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
 } }); (&raw mut (*this).automaton_).write(( * _a0 ) . automaton_ ); Constructor::construct( &raw mut (*this).first_ , ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).text_).write(std::mem::replace( &mut ( * _a0 ) . text_  , vec![0]) ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
 } }); (&raw mut (*this).begin_).write(( * _a0 ) . begin_ ); (&raw mut (*this).end_).write(( * _a0 ) . end_ ); (&raw mut (*this).current_).write(( * _a0 ) . current_ ); Constructor::construct( &raw mut (*this).captures_ , ((& mut ( * _a0 ) . captures_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
 } }); (&raw mut (*this).flags_).write(( * _a0 ) . flags_ ); (&raw mut (*this).whole_).write(( * _a0 ) . whole_ ); (&raw mut (*this).found_).write(( * _a0 ) . found_ ); (&raw mut (*this).longest_).write(( * _a0 ) . longest_ ); Constructor::construct( &raw mut (*this).repeat_position_ , ((& mut ( * _a0 ) . repeat_position_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).repeat_position_));
 } }); Constructor::construct( &raw mut (*this).repeat_count_ , ((& mut ( * _a0 ) . repeat_count_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).repeat_count_));
 } }); Constructor::construct( &raw mut (*this).frames_ , ((& mut ( * _a0 ) . frames_ ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
 } }); } }
pub type std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = i32;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge:
    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame {
    pub kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    pub id: i64,
    pub current: i64,
    pub position: i64,
    pub count: i32,
    pub flag: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    pub results:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    automaton_: *const std___cpp2rust_regex_automaton_std_regex_traits_char__,
    first_: *const libc::c_char,
    text_: Vec<libc::c_char>,
    begin_: i64,
    end_: i64,
    current_: i64,
    captures_:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    flags_: std_regex_constants_match_flag_type,
    whole_: bool,
    found_: bool,
    longest_: i64,
    repeat_position_: CxxVector<i64>,
    repeat_count_: CxxVector<i32>,
    frames_: CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton =
            automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__;
        {
            temporary!(__tmp_92: CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_92 = CxxAllocator::zero_init());
                throwing_vector_construct_118(
                    &raw mut (*this).results,
                    (*automaton).subexpressions,
                    LvalueRef::bind(&mut __tmp_92),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
            }
        });
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        (&raw mut (*this).text_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_119(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        {
            temporary!(__tmp_93: CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_93 = CxxAllocator::zero_init());
                throwing_vector_construct_118(
                    &raw mut (*this).captures_,
                    (*automaton).subexpressions,
                    LvalueRef::bind(&mut __tmp_93),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
            }
        });
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        {
            temporary!(__tmp_94: CxxAllocator<i64> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_94 = CxxAllocator::zero_init());
                throwing_vector_construct_116(
                    &raw mut (*this).repeat_position_,
                    ((*automaton).states).size(),
                    LvalueRef::bind(&mut __tmp_94),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_position_,
                ));
            }
        });
        {
            temporary!(__tmp_95: CxxAllocator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_95 = CxxAllocator::zero_init());
                throwing_vector_construct_117(
                    &raw mut (*this).repeat_count_,
                    ((*automaton).states).size(),
                    LvalueRef::bind(&mut __tmp_95),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_count_,
                ));
            }
        });
        Constructor::construct(&raw mut (*this).frames_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
            }
        });
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_43(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_41(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_42(_a)
                })
            };
        }
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::load_4(
            LvalueRef::bind(this),
            last,
            RandomAccessIteratorTag,
        );
    }
    pub unsafe fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        (*this).whole_ = true;
        return std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
            LvalueRef::bind(this),
            0_i64,
        );
    }
    pub unsafe fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
            LvalueRef::bind(this),
            0_i64,
        ) {
            return true;
        }
        if (({
            let _a: std_regex_constants_match_flag_type = (*this).flags_;
            operator_bitand_40(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_44(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        'loop_: while ((*this).begin_) != ((*this).end_) {
            (*this).begin_.prefix_inc();
            if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this),
                0_i64,
            ) {
                return true;
            }
        }
        return false;
    }
    unsafe fn load_4(
        this: LvalueRef<Self>,
        mut _a0: *const libc::c_char,
        mut _a1: RandomAccessIteratorTag,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
    }
    unsafe fn at_6(
        this: LvalueRef<Const<Self>>,
        mut position: i64,
        mut _a1: RandomAccessIteratorTag,
    ) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return *(*this).first_.offset((position) as isize);
    }
    unsafe fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_6(
            LvalueRef::bind(this),
            position,
            RandomAccessIteratorTag,
        );
    }
    unsafe fn previous(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) > (0_i64) {
            return {
                let _position: i64 = ((*this).current_) - (1_i64);
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                    LvalueRef::bind(this),
                    _position,
                )
            };
        }
        let mut it: *const libc::c_char = (*this).first_;
        it.prefix_dec();
        return *it;
    }
    unsafe fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        (*this).current_ = (*this).begin_;
        (*this).found_ = false;
        (*this).longest_ = -1_i32 as i64;
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&mut (*this).results).bind_lvalue_const(),
        )
        .as_ptr();
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::visit(
            LvalueRef::bind(this),
            start,
        );
        return (*this).found_;
    }
    unsafe fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let base: usize = ((*this).frames_).size();
        'loop_: while true {
            'loop_: while (id) >= (0_i64) {
                id = std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::step(
                    LvalueRef::bind(this),
                    id,
                );
            }
            if (((*this).frames_).size()) == (base) {
                return;
            }
            let last: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
                *((*this).frames_).back();
            CxxVector::pop_back((&mut (*this).frames_).bind_lvalue());
            (*this).current_ = last.current;
            id = std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::resume(
                LvalueRef::bind(this),
                LvalueRef::bind(&last),
            );
        }
    }
    unsafe fn push(
        this: LvalueRef<Self>,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let mut f: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            <std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>::default(
            );
        f.kind = kind;
        f.id = id;
        f.current = (*this).current_;
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((&mut (*this).frames_).bind_lvalue(), f);
    }
    unsafe fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let state: std___cpp2rust_regex_state =
            *((*(*this).automaton_).states).element(id as usize);
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (((*this).current_) == ((*this).end_))
                        || (!({
                            let __object =
                                &raw const (*((*(*this).automaton_).matchers).element(state.index));
                            let _c: libc::c_char = {
                                let _position: i64 = (*this).current_;
                                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                            };
                            let _traits: *const std_regex_traits_char_ =
                                &(*(*this).automaton_).traits;
                            std___cpp2rust_regex_matcher_std_regex_traits_char__::matches(
                                LvalueRef::bind(__object),
                                _c,
                                LvalueRef::bind(_traits),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    (*this).current_.prefix_inc();
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
                        return state.next;
                    }
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat , ) { state . alt } else { state . next } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).first;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin , _id , _position , 0 , false , )
                    };
                    (*((*this).captures_).element(state.index)).first = (*this).current_;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).second;
                        let _flag: bool = (*((*this).captures_).element(state.index)).matched;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end , _id , _position , 0 , _flag , )
                    };
                    (*((*this).captures_).element(state.index)).second = (*this).current_;
                    (*((*this).captures_).element(state.index)).matched = true;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if   (   std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if   (   std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        let __object = this;
                        let _group: *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::accept(
                        LvalueRef::bind(this),
                    );
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
        >,
    ) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let last = last.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
        'switch: {
            match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let position: i64 = *((*this).repeat_position_).element(id as usize);
        let count: i32 = *((*this).repeat_count_).element(id as usize);
        let moved: bool = ((count) == (0)) || ((position) != ((*this).current_));
        if (!(moved)) && ((count) >= (2)) {
            return false;
        }
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push(
            LvalueRef::bind(this),
            kind,
            id,
            position,
            count,
            false,
        );
        (*((*this).repeat_position_).element(id as usize)) = (*this).current_;
        (*((*this).repeat_count_).element(id as usize)) = if moved { 1 } else { (count) + (1) };
        return true;
    }
    unsafe fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
        >,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let group = group.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
        if !((*group).matched) {
            return false;
        }
        let length: i64 = ((*group).second) - ((*group).first);
        if (length) > (((*this).end_) - ((*this).current_)) {
            return false;
        }
        let icase: bool = (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
        {
            let mut i: i64 = 0_i64;
            'loop_: while (i) < (length) {
                'for_body: {
                    let a: libc::c_char =
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind((this).cast_const()),
                            ((*group).first) + (i),
                        );
                    let b: libc::c_char = {
                        let _position: i64 = ((*this).current_) + (i);
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind((this).cast_const()),
                            _position,
                        )
                    };
                    if if icase {
                        (std_regex_traits_char_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            a,
                        ) as i32)
                            != (std_regex_traits_char_::translate_nocase(
                                LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                                b,
                            ) as i32)
                    } else {
                        (a as i32) != (b as i32)
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).current_ += length;
        return true;
    }
    unsafe fn accept(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if (((*this).whole_) && (((*this).current_) != ((*this).end_)))
            || ((((*this).current_) == ((*this).begin_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_40(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        } else if ((*this).longest_) < ((*this).current_) {
            (*this).longest_ = (*this).current_;
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    unsafe fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |results_before| Constructor::construct(
                results_before,
                ((&mut (*this).results).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |captures_before| Constructor::construct(
                captures_before,
                ((&mut (*this).captures_).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            temporary!(__tmp_96: CxxAllocator<i64> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_96 = CxxAllocator::zero_init());
                throwing_vector_construct_116(
                    repeat_position,
                    ((*this).repeat_position_).size(),
                    LvalueRef::bind(&mut __tmp_96),
                )
            }
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            temporary!(__tmp_97: CxxAllocator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_97 = CxxAllocator::zero_init());
                throwing_vector_construct_117(
                    repeat_count,
                    ((*this).repeat_count_).size(),
                    LvalueRef::bind(&mut __tmp_97),
                )
            }
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| Constructor::construct(
                repeat_position_before,
                ((&mut (*this).repeat_position_).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            Constructor::construct(
                repeat_count_before,
                ((&mut (*this).repeat_count_).bind_lvalue_const(),),
            )
        });
        let begin: i64 = (*this).begin_;
        let current: i64 = (*this).current_;
        let longest: i64 = (*this).longest_;
        let whole: bool = (*this).whole_;
        let found: bool = (*this).found_;
        (*this).begin_ = (*this).current_;
        (*this).whole_ = false;
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&mut (*this).captures_).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count).bind_lvalue_const(),
        )
        .as_ptr();
        let matches: bool =
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this),
                start,
            );
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&captures_before).bind_lvalue_const(),
        )
        .as_ptr();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).results).size()) {
                    'for_body: {
                        if (*((*this).results).element(i)).matched {
                            (*((*this).captures_).element(i)) = *((*this).results).element(i);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&results_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count_before).bind_lvalue_const(),
        )
        .as_ptr();
        (*this).begin_ = begin;
        (*this).current_ = current;
        (*this).longest_ = longest;
        (*this).whole_ = whole;
        (*this).found_ = found;
        return matches;
    }
    unsafe fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return ((({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_29(_a, 2048 as std_regex_constants_syntax_option_type)
            }) as u32)
                != (0_u32));
    }
    unsafe fn ends_line(mut c: libc::c_char) -> bool {
        return ((c as i32) == (('\n' as libc::c_char) as i32))
            || ((c as i32) == (('\r' as libc::c_char) as i32));
    }
    unsafe fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) == ((*this).begin_) {
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32)
            {
                return true;
            }
        }
        return (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
            LvalueRef::bind(this),
        ))
            && (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line(
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous(
                    LvalueRef::bind(this),
                ),
            ));
    }
    unsafe fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) == ((*this).end_) {
            return (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 2 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32);
        }
        return (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
            LvalueRef::bind(this),
        ))
            && (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line(
                {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                        LvalueRef::bind(this),
                        _position,
                    )
                },
            ));
    }
    unsafe fn is_word(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let name: [libc::c_char; 1] = [('w' as libc::c_char) as libc::c_char];
        return {
            let __object = &raw const (*(*this).automaton_).traits;
            let _mask: u32 = {
                let _first: *const libc::c_char = name.as_ptr();
                let _last: *const libc::c_char = name.as_ptr().offset((1) as isize);
                std_regex_traits_char_::lookup_classname_8_const_char_ptr(
                    LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                    _first,
                    _last,
                    false,
                )
            };
            std_regex_traits_char_::isctype(LvalueRef::bind(__object), c, _mask)
        };
    }
    unsafe fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((((*this).current_) == ((*this).begin_))
            && ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_40(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            && ({
                let __object = this;
                let _c: libc::c_char =
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous(
                        LvalueRef::bind(this),
                    );
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        let right: bool = (((*this).current_) != ((*this).end_))
            && ({
                let __object = this;
                let _c: libc::c_char = {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                        LvalueRef::bind(this),
                        _position,
                    )
                };
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        return (left as i32) != (right as i32);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&mut (*_a0).results).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
            }
        });
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
            }
        });
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_position_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_count_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
            }
        });
    }
}
pub type std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame {
    pub kind:
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    pub id: i64,
    pub current: i64,
    pub position: i64,
    pub count: i32,
    pub flag: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    pub results: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    automaton_: *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__,
    first_: *const i32,
    text_: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    begin_: i64,
    end_: i64,
    current_: i64,
    captures_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    flags_: std_regex_constants_match_flag_type,
    whole_: bool,
    found_: bool,
    longest_: i64,
    repeat_position_: CxxVector<i64>,
    repeat_count_: CxxVector<i32>,
    frames_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton =
            automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        {
            temporary!(__tmp_98: CxxAllocator<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_98 = CxxAllocator::zero_init());
                throwing_vector_construct_120(
                    &raw mut (*this).results,
                    (*automaton).subexpressions,
                    LvalueRef::bind(&mut __tmp_98),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
            }
        });
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            &raw mut (*this).text_,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_121(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        {
            temporary!(__tmp_99: CxxAllocator<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_99 = CxxAllocator::zero_init());
                throwing_vector_construct_120(
                    &raw mut (*this).captures_,
                    (*automaton).subexpressions,
                    LvalueRef::bind(&mut __tmp_99),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
            }
        });
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        {
            temporary!(__tmp_100: CxxAllocator<i64> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_100 = CxxAllocator::zero_init());
                throwing_vector_construct_116(
                    &raw mut (*this).repeat_position_,
                    ((*automaton).states).size(),
                    LvalueRef::bind(&mut __tmp_100),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_position_,
                ));
            }
        });
        {
            temporary!(__tmp_101: CxxAllocator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_101 = CxxAllocator::zero_init());
                throwing_vector_construct_117(
                    &raw mut (*this).repeat_count_,
                    ((*automaton).states).size(),
                    LvalueRef::bind(&mut __tmp_101),
                )
            }
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_count_,
                ));
            }
        });
        Constructor::construct(&raw mut (*this).frames_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
            }
        });
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_43(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_41(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_42(_a)
                })
            };
        }
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::load_4(
            LvalueRef::bind(this),
            last,
            RandomAccessIteratorTag,
        );
    }
    pub unsafe fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        (*this).whole_ = true;
        return std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
            LvalueRef::bind(this),
            0_i64,
        );
    }
    pub unsafe fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
            LvalueRef::bind(this),
            0_i64,
        ) {
            return true;
        }
        if (({
            let _a: std_regex_constants_match_flag_type = (*this).flags_;
            operator_bitand_40(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_44(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        'loop_: while ((*this).begin_) != ((*this).end_) {
            (*this).begin_.prefix_inc();
            if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this),
                0_i64,
            ) {
                return true;
            }
        }
        return false;
    }
    unsafe fn load_4(this: LvalueRef<Self>, mut _a0: *const i32, mut _a1: RandomAccessIteratorTag) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
    }
    unsafe fn at_6(
        this: LvalueRef<Const<Self>>,
        mut position: i64,
        mut _a1: RandomAccessIteratorTag,
    ) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return *(*this).first_.offset((position) as isize);
    }
    unsafe fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_6(
            LvalueRef::bind(this),
            position,
            RandomAccessIteratorTag,
        );
    }
    unsafe fn previous(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) > (0_i64) {
            return {
                let _position: i64 = ((*this).current_) - (1_i64);
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8(
                    LvalueRef::bind(this),
                    _position,
                )
            };
        }
        let mut it: *const i32 = (*this).first_;
        it.prefix_dec();
        return *it;
    }
    unsafe fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        (*this).current_ = (*this).begin_;
        (*this).found_ = false;
        (*this).longest_ = -1_i32 as i64;
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&mut (*this).results).bind_lvalue_const(),
        )
        .as_ptr();
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::visit(
            LvalueRef::bind(this),
            start,
        );
        return (*this).found_;
    }
    unsafe fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let base: usize = ((*this).frames_).size();
        'loop_: while true {
            'loop_: while (id) >= (0_i64) {
                id = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::step ( LvalueRef::bind(this ) , id , ) ;
            }
            if (((*this).frames_).size()) == (base) {
                return;
            }
            let last : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame =  *(( * this ) . frames_ ).back()  ;
            CxxVector::pop_back((&mut (*this).frames_).bind_lvalue());
            (*this).current_ = last.current;
            id =
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::resume(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&last),
                );
        }
    }
    unsafe fn push(
        this: LvalueRef<Self>,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let mut f : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame = <std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >::default() ;
        f.kind = kind;
        f.id = id;
        f.current = (*this).current_;
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((&mut (*this).frames_).bind_lvalue(), f);
    }
    unsafe fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let state: std___cpp2rust_regex_state =
            *((*(*this).automaton_).states).element(id as usize);
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (((*this).current_) == ((*this).end_))
                        || (!({
                            let __object =
                                &raw const (*((*(*this).automaton_).matchers).element(state.index));
                            let _c: i32 = {
                                let _position: i64 = (*this).current_;
                                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                            };
                            let _traits: *const std_regex_traits_wchar_t_ =
                                &(*(*this).automaton_).traits;
                            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::matches(
                                LvalueRef::bind(__object),
                                _c,
                                LvalueRef::bind(_traits),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    (*this).current_.prefix_inc();
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
                        return state.next;
                    }
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat , ) { state . alt } else { state . next } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).first;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin , _id , _position , 0 , false , )
                    };
                    (*((*this).captures_).element(state.index)).first = (*this).current_;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).second;
                        let _flag: bool = (*((*this).captures_).element(state.index)).matched;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end , _id , _position , 0 , _flag , )
                    };
                    (*((*this).captures_).element(state.index)).second = (*this).current_;
                    (*((*this).captures_).element(state.index)).matched = true;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if   (   std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if   (   std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        let __object = this;
                        let _group: *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::accept ( LvalueRef::bind(this ) , ) ;
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    ) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let last =  last.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  ;
        'switch: {
            match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_29 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let position: i64 = *((*this).repeat_position_).element(id as usize);
        let count: i32 = *((*this).repeat_count_).element(id as usize);
        let moved: bool = ((count) == (0)) || ((position) != ((*this).current_));
        if (!(moved)) && ((count) >= (2)) {
            return false;
        }
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push(
            LvalueRef::bind(this),
            kind,
            id,
            position,
            count,
            false,
        );
        (*((*this).repeat_position_).element(id as usize)) = (*this).current_;
        (*((*this).repeat_count_).element(id as usize)) = if moved { 1 } else { (count) + (1) };
        return true;
    }
    unsafe fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let group =  group.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  ;
        if !((*group).matched) {
            return false;
        }
        let length: i64 = ((*group).second) - ((*group).first);
        if (length) > (((*this).end_) - ((*this).current_)) {
            return false;
        }
        let icase: bool = (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
        {
            let mut i: i64 = 0_i64;
            'loop_: while (i) < (length) {
                'for_body: {
                    let a : i32 = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) ,   ( ( * group ) . first ) + ( i )   , ) ;
                    let b: i32 = {
                        let _position: i64 = ((*this).current_) + (i);
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                    };
                    if if icase {
                        (std_regex_traits_wchar_t_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            a,
                        )) != (std_regex_traits_wchar_t_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            b,
                        ))
                    } else {
                        (a) != (b)
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).current_ += length;
        return true;
    }
    unsafe fn accept(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if (((*this).whole_) && (((*this).current_) != ((*this).end_)))
            || ((((*this).current_) == ((*this).begin_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_40(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        } else if ((*this).longest_) < ((*this).current_) {
            (*this).longest_ = (*this).current_;
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    unsafe fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |results_before| Constructor::construct(
                results_before,
                ((&mut (*this).results).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |captures_before| Constructor::construct(
                captures_before,
                ((&mut (*this).captures_).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            temporary!(__tmp_102: CxxAllocator<i64> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_102 = CxxAllocator::zero_init());
                throwing_vector_construct_116(
                    repeat_position,
                    ((*this).repeat_position_).size(),
                    LvalueRef::bind(&mut __tmp_102),
                )
            }
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            temporary!(__tmp_103: CxxAllocator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_103 = CxxAllocator::zero_init());
                throwing_vector_construct_117(
                    repeat_count,
                    ((*this).repeat_count_).size(),
                    LvalueRef::bind(&mut __tmp_103),
                )
            }
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| Constructor::construct(
                repeat_position_before,
                ((&mut (*this).repeat_position_).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            Constructor::construct(
                repeat_count_before,
                ((&mut (*this).repeat_count_).bind_lvalue_const(),),
            )
        });
        let begin: i64 = (*this).begin_;
        let current: i64 = (*this).current_;
        let longest: i64 = (*this).longest_;
        let whole: bool = (*this).whole_;
        let found: bool = (*this).found_;
        (*this).begin_ = (*this).current_;
        (*this).whole_ = false;
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&mut (*this).captures_).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count).bind_lvalue_const(),
        )
        .as_ptr();
        let matches: bool =
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this),
                start,
            );
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&captures_before).bind_lvalue_const(),
        )
        .as_ptr();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).results).size()) {
                    'for_body: {
                        if (*((*this).results).element(i)).matched {
                            (*((*this).captures_).element(i)) = *((*this).results).element(i);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&results_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count_before).bind_lvalue_const(),
        )
        .as_ptr();
        (*this).begin_ = begin;
        (*this).current_ = current;
        (*this).longest_ = longest;
        (*this).whole_ = whole;
        (*this).found_ = found;
        return matches;
    }
    unsafe fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return ((({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_29(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_29(_a, 2048 as std_regex_constants_syntax_option_type)
            }) as u32)
                != (0_u32));
    }
    unsafe fn ends_line(mut c: i32) -> bool {
        return ((c) == (('\n' as libc::c_char) as i32))
            || ((c) == (('\r' as libc::c_char) as i32));
    }
    unsafe fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) == ((*this).begin_) {
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32)
            {
                return true;
            }
        }
        return ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this ) , ) , ) ) ;
    }
    unsafe fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) == ((*this).end_) {
            return (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 2 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32);
        }
        return ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line (   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this ) , _position , ) }   , ) ) ;
    }
    unsafe fn is_word(this: LvalueRef<Const<Self>>, mut c: i32) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let name: [i32; 1] = [('w' as libc::c_char) as i32];
        return {
            let __object = &raw const (*(*this).automaton_).traits;
            let _mask: u32 = {
                let _first: *const i32 = name.as_ptr();
                let _last: *const i32 = name.as_ptr().offset((1) as isize);
                std_regex_traits_wchar_t_::lookup_classname_8_const_wchar_t_ptr(
                    LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                    _first,
                    _last,
                    false,
                )
            };
            std_regex_traits_wchar_t_::isctype(LvalueRef::bind(__object), c, _mask)
        };
    }
    unsafe fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((((*this).current_) == ((*this).begin_))
            && ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_40(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_40(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            && ({
                let __object = this;
                let _c: i32  = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        let right: bool = (((*this).current_) != ((*this).end_))
            && ({
                let __object = this;
                let _c: i32 = {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this ) , _position , )
                };
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        return (left as i32) != (right as i32);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&(*_a0).results).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
            }
        });
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            &raw mut (*this).text_,
            LvalueRef::bind(&(*_a0).text_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&(*_a0).captures_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
            }
        });
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&(*_a0).repeat_position_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_position_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&(*_a0).repeat_count_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_count_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&(*_a0).frames_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
            }
        });
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&mut (*_a0).results).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).results));
            }
        });
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            &raw mut (*this).text_,
            RvalueRef::bind(&mut (*_a0).text_),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
            }
        });
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).captures_));
            }
        });
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_position_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &raw mut (*this).repeat_count_,
                ));
            }
        });
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).frames_));
            }
        });
    }
}
pub unsafe fn regex_match_122(
    s: LvalueRef<Const<Vec<libc::c_char>>>,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    object!(results, std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_1());
    {
        temporary!(__tmp_104: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_104 = RandomAccessIterator::Vec((*s).as_ptr().cast_mut()));
            temporary!(
                __tmp_105 = RandomAccessIterator::Vec((*s).as_ptr().add((*s).len() - 1).cast_mut())
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(&mut __tmp_104),
                ParameterObject::bind(&mut __tmp_105),
                LvalueRef::bind(&mut results),
                LvalueRef::bind(re),
                flags,
                true,
            )
        };
    };
}
pub unsafe fn regex_search_106(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_ptr()
        as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    return __cpp2rust_regex_run_111(
        first,
        last,
        LvalueRef::bind(results),
        LvalueRef::bind(re),
        flags,
        false,
    );
}
pub unsafe fn regex_search_107(
    mut first: *const i32,
    mut last: *const i32,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results =  results.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
    let re = re.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
    return __cpp2rust_regex_run_113(
        first,
        last,
        LvalueRef::bind(results),
        LvalueRef::bind(re),
        flags,
        false,
    );
}
pub unsafe fn regex_search_108(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let results =  results.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    {
        temporary!(__tmp_106: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_106,
                Constructor::construct(&raw mut __tmp_106, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_107,
                Constructor::construct(&raw mut __tmp_107, ((last).bind_lvalue_const(),))
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(&mut __tmp_106),
                ParameterObject::bind(&mut __tmp_107),
                LvalueRef::bind(results),
                LvalueRef::bind(re),
                flags,
                false,
            )
        };
    };
}
pub unsafe fn regex_search_123(
    s: LvalueRef<Const<Vec<libc::c_char>>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    let results =  results.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    {
        temporary!(__tmp_108: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_109: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_108 = RandomAccessIterator::Vec((*s).as_ptr().cast_mut()));
            temporary!(
                __tmp_109 = RandomAccessIterator::Vec((*s).as_ptr().add((*s).len() - 1).cast_mut())
            );
            __cpp2rust_regex_run_109(
                ParameterObject::bind(&mut __tmp_108),
                ParameterObject::bind(&mut __tmp_109),
                LvalueRef::bind(results),
                LvalueRef::bind(re),
                flags,
                false,
            )
        };
    };
}
static mut names_73: std::cell::LazyCell<[*const libc::c_char; 65]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"NUL".as_ptr(),
            c"SOH".as_ptr(),
            c"STX".as_ptr(),
            c"ETX".as_ptr(),
            c"EOT".as_ptr(),
            c"ENQ".as_ptr(),
            c"ACK".as_ptr(),
            c"alert".as_ptr(),
            c"backspace".as_ptr(),
            c"tab".as_ptr(),
            c"newline".as_ptr(),
            c"vertical-tab".as_ptr(),
            c"form-feed".as_ptr(),
            c"carriage-return".as_ptr(),
            c"SO".as_ptr(),
            c"SI".as_ptr(),
            c"DLE".as_ptr(),
            c"DC1".as_ptr(),
            c"DC2".as_ptr(),
            c"DC3".as_ptr(),
            c"DC4".as_ptr(),
            c"NAK".as_ptr(),
            c"SYN".as_ptr(),
            c"ETB".as_ptr(),
            c"CAN".as_ptr(),
            c"EM".as_ptr(),
            c"SUB".as_ptr(),
            c"ESC".as_ptr(),
            c"IS4".as_ptr(),
            c"IS3".as_ptr(),
            c"IS2".as_ptr(),
            c"IS1".as_ptr(),
            c"space".as_ptr(),
            c"exclamation-mark".as_ptr(),
            c"quotation-mark".as_ptr(),
            c"number-sign".as_ptr(),
            c"dollar-sign".as_ptr(),
            c"percent-sign".as_ptr(),
            c"ampersand".as_ptr(),
            c"apostrophe".as_ptr(),
            c"left-parenthesis".as_ptr(),
            c"right-parenthesis".as_ptr(),
            c"asterisk".as_ptr(),
            c"plus-sign".as_ptr(),
            c"comma".as_ptr(),
            c"hyphen".as_ptr(),
            c"period".as_ptr(),
            c"slash".as_ptr(),
            c"zero".as_ptr(),
            c"one".as_ptr(),
            c"two".as_ptr(),
            c"three".as_ptr(),
            c"four".as_ptr(),
            c"five".as_ptr(),
            c"six".as_ptr(),
            c"seven".as_ptr(),
            c"eight".as_ptr(),
            c"nine".as_ptr(),
            c"colon".as_ptr(),
            c"semicolon".as_ptr(),
            c"less-than-sign".as_ptr(),
            c"equals-sign".as_ptr(),
            c"greater-than-sign".as_ptr(),
            c"question-mark".as_ptr(),
            c"commercial-at".as_ptr(),
        ]
    });
static mut more_names_74: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"left-square-bracket".as_ptr(),
            c"backslash".as_ptr(),
            c"right-square-bracket".as_ptr(),
            c"circumflex".as_ptr(),
            c"underscore".as_ptr(),
            c"grave-accent".as_ptr(),
        ]
    });
static mut last_names_75: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"left-curly-bracket".as_ptr(),
            c"vertical-line".as_ptr(),
            c"right-curly-bracket".as_ptr(),
            c"tilde".as_ptr(),
            c"DEL".as_ptr(),
        ]
    });
static mut names_76: std::cell::LazyCell<[*const libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"d".as_ptr(),
            c"w".as_ptr(),
            c"s".as_ptr(),
            c"alnum".as_ptr(),
            c"alpha".as_ptr(),
            c"blank".as_ptr(),
            c"cntrl".as_ptr(),
            c"digit".as_ptr(),
            c"graph".as_ptr(),
            c"lower".as_ptr(),
            c"print".as_ptr(),
            c"punct".as_ptr(),
            c"space".as_ptr(),
            c"upper".as_ptr(),
            c"xdigit".as_ptr(),
        ]
    });
static mut masks_77: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
    [
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ]
});
static mut names_78: std::cell::LazyCell<[*const libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"d".as_ptr(),
            c"w".as_ptr(),
            c"s".as_ptr(),
            c"alnum".as_ptr(),
            c"alpha".as_ptr(),
            c"blank".as_ptr(),
            c"cntrl".as_ptr(),
            c"digit".as_ptr(),
            c"graph".as_ptr(),
            c"lower".as_ptr(),
            c"print".as_ptr(),
            c"punct".as_ptr(),
            c"space".as_ptr(),
            c"upper".as_ptr(),
            c"xdigit".as_ptr(),
        ]
    });
static mut masks_79: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
    [
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ]
});
pub unsafe fn show_124(
    mut pattern: *const libc::c_char,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut flags: std_regex_constants_syntax_option_type,
    mut mf: std_regex_constants_match_flag_type,
) {
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    match ::libcc2rs::catch::<()>(&["St11regex_error"], || unsafe {
        object!(
            re,
            std_basic_regex_char__std_regex_traits_char__::constructor_2(pattern, flags)
        );
        object!(m, std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_1());
        let mut found: bool = regex_search_123(
            LvalueRef::bind(text),
            LvalueRef::bind(&mut m),
            LvalueRef::bind(&re),
            mf,
        );
        libc:: printf ( c"/%s/ ~ \'%s\': %d %zu" .as_ptr() as *const libc::c_char ,   pattern   ,   (  * text   ).as_ptr()   ,     found as i32     ,   std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::size ( LvalueRef::bind(&raw const m ) , )   , ) ;
        {
            let mut i: usize = 0_usize;
            'loop_: while   ( i ) < ( std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::size ( LvalueRef::bind(&raw const m ) , ) )   { 'for_body: { { temporary!(__tmp_110: Vec<libc::c_char> = ZeroInitialization::zero_init());libc:: printf ( c" [%s|%td|%td|%d]" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_110, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind(&raw const ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const m ) , i , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) ) , &raw mut __tmp_110 , ) )   ).as_ptr()   ,   std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::position ( LvalueRef::bind(&raw const m ) , i , )   ,   std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::length ( LvalueRef::bind(&raw const m ) , i , )   ,     ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const m ) , i , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . matched as i32     , ) } ;
} i .prefix_inc() ;
}
        }
        if found {
            {
                temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_112: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc:: printf ( c" p=\'%s\' s=\'%s\'" .as_ptr() as *const libc::c_char ,   ( *temporary!(__tmp_111, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind(&raw const ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::prefix ( LvalueRef::bind(&raw const m ) , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) ) , &raw mut __tmp_111 , ) )   ).as_ptr()   ,   ( *temporary!(__tmp_112, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::str ( LvalueRef::bind(&raw const ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::suffix ( LvalueRef::bind(&raw const m ) , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) ) , &raw mut __tmp_112 , ) )   ).as_ptr()   , )
            };
        }
        libc::printf(
            c" full=%d marks=%u\n".as_ptr() as *const libc::c_char,
            regex_match_122(LvalueRef::bind(text), LvalueRef::bind(&re), mf) as i32,
            std_basic_regex_char__std_regex_traits_char__::mark_count(LvalueRef::bind(
                &raw const re,
            )),
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_regex_error>("St11regex_error") {
                let e: *const std_regex_error = __thrown;
                libc::printf(
                    c"/%s/: error %d %s\n".as_ptr() as *const libc::c_char,
                    pattern,
                    std_regex_error::code(LvalueRef::bind(&raw const (*e))) as i32,
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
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
    {
        temporary!(__tmp_113: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_113 = std::slice::from_raw_parts(
                    c"ab12cd34".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"ab12cd34".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"([0-9]+)".as_ptr(),
                LvalueRef::bind(&mut __tmp_113),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_114: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_114 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a|ab|abc".as_ptr(),
                LvalueRef::bind(&mut __tmp_114),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_115 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a|ab|abc".as_ptr(),
                LvalueRef::bind(&mut __tmp_115),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_116: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_116 = std::slice::from_raw_parts(
                    c"abb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(a*)(ab)*(b*)".as_ptr(),
                LvalueRef::bind(&mut __tmp_116),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_117: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_117 = std::slice::from_raw_parts(
                    c"abb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(a*)(ab)*(b*)".as_ptr(),
                LvalueRef::bind(&mut __tmp_117),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_118: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_118 = std::slice::from_raw_parts(
                    c"key = \"some value\"".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"key = \"some value\"".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"^(\\w+)\\s*=\\s*(\"[^\"]*\"|\\d+)$".as_ptr(),
                LvalueRef::bind(&mut __tmp_118),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_119: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_119 = std::slice::from_raw_parts(
                    c"me joe@example.com x".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"me joe@example.com x".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(\\w+)@(\\w+)\\.com".as_ptr(),
                LvalueRef::bind(&mut __tmp_119),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_120: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_120 = std::slice::from_raw_parts(
                    c"aXXbYYb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aXXbYYb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a.*?b".as_ptr(),
                LvalueRef::bind(&mut __tmp_120),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_121: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_121 = std::slice::from_raw_parts(
                    c"aXXbYYb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aXXbYYb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a.*b".as_ptr(),
                LvalueRef::bind(&mut __tmp_121),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_122: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_122 = std::slice::from_raw_parts(
                    c"abababab".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abababab".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(ab){2,3}".as_ptr(),
                LvalueRef::bind(&mut __tmp_122),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_123: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_123 = std::slice::from_raw_parts(
                    c"abababab".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abababab".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(ab){2,3}?".as_ptr(),
                LvalueRef::bind(&mut __tmp_123),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_124 = std::slice::from_raw_parts(
                    c"aaaa".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aaaa".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a{3}".as_ptr(),
                LvalueRef::bind(&mut __tmp_124),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_125: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_125 = std::slice::from_raw_parts(
                    c"aaaa".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aaaa".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a{2,}".as_ptr(),
                LvalueRef::bind(&mut __tmp_125),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_126: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_126 = std::slice::from_raw_parts(
                    c"aaab".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aaab".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(a{0,2}){2}b".as_ptr(),
                LvalueRef::bind(&mut __tmp_126),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_127: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_127 = std::slice::from_raw_parts(
                    c"ac".as_ptr(),
                    (0..).take_while(|&i| *(c"ac".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a)(b)?(c)?".as_ptr(),
                LvalueRef::bind(&mut __tmp_127),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_128: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_128 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a)|(b)".as_ptr(),
                LvalueRef::bind(&mut __tmp_128),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_129: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_129 = std::slice::from_raw_parts(
                    c"zaacbbbcac".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"zaacbbbcac".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(z)((a+)?(b+)?(c))*".as_ptr(),
                LvalueRef::bind(&mut __tmp_129),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_130: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_130 = std::slice::from_raw_parts(
                    c"abcabcx".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abcabcx".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(.*)\\1".as_ptr(),
                LvalueRef::bind(&mut __tmp_130),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_131: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_131 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a*)*".as_ptr(),
                LvalueRef::bind(&mut __tmp_131),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_132: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_132 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a*)+".as_ptr(),
                LvalueRef::bind(&mut __tmp_132),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_133: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_133 = std::slice::from_raw_parts(
                    c"ababc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"ababc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(?:a|b)+c".as_ptr(),
                LvalueRef::bind(&mut __tmp_133),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_134: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_134 = std::slice::from_raw_parts(
                    c"a foo b".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a foo b".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"\\bfoo\\b".as_ptr(),
                LvalueRef::bind(&mut __tmp_134),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_135: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_135 = std::slice::from_raw_parts(
                    c"foo".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"foo".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"\\Boo".as_ptr(),
                LvalueRef::bind(&mut __tmp_135),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_136: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_136 = std::slice::from_raw_parts(
                    c"foobaz foobar".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"foobaz foobar".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"foo(?=bar)".as_ptr(),
                LvalueRef::bind(&mut __tmp_136),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_137: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_137 = std::slice::from_raw_parts(
                    c"foobar foobaz".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"foobar foobaz".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"foo(?!bar)".as_ptr(),
                LvalueRef::bind(&mut __tmp_137),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_138: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_138 = std::slice::from_raw_parts(
                    c"baaabac".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"baaabac".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(?=(a+))a*b\\1".as_ptr(),
                LvalueRef::bind(&mut __tmp_138),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_139: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_139 = std::slice::from_raw_parts(
                    c"xy".as_ptr(),
                    (0..).take_while(|&i| *(c"xy".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"x(?=^y)".as_ptr(),
                LvalueRef::bind(&mut __tmp_139),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_140: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_140 = std::slice::from_raw_parts(
                    c"9 x_1".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"9 x_1".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[[:alpha:]_][[:alnum:]_]*".as_ptr(),
                LvalueRef::bind(&mut __tmp_140),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_141: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_141 = std::slice::from_raw_parts(
                    c"abcxyzabc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abcxyzabc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[^a-c]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_141),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_142: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_142 = std::slice::from_raw_parts(
                    c"foo&".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"foo&".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[a-z&&]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_142),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_143 = std::slice::from_raw_parts(
                    c"1-2".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"1-2".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[\\d-]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_143),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_144: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_144 = std::slice::from_raw_parts(
                    c"a-a".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a-a".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[a-]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_144),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_145: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_145 = std::slice::from_raw_parts(
                    c"-a".as_ptr(),
                    (0..).take_while(|&i| *(c"-a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"[-a]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_145),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_146: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_146 = std::slice::from_raw_parts(
                    c"]a".as_ptr(),
                    (0..).take_while(|&i| *(c"]a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"[]a]".as_ptr(),
                LvalueRef::bind(&mut __tmp_146),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_147 = std::slice::from_raw_parts(
                    c"]ab".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"]ab".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[^]a]".as_ptr(),
                LvalueRef::bind(&mut __tmp_147),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_148: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_148 = std::slice::from_raw_parts(
                    c"a-x".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a-x".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[[.hyphen.]x]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_148),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_149: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_149 = std::slice::from_raw_parts(
                    c"xAa".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"xAa".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[[=a=]]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_149),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_150: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_150 = std::slice::from_raw_parts(
                    c"$a.b".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"$a.b".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[\\w.]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_150),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_151: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_151 = std::slice::from_raw_parts(
                    c"xhello C".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"xhello C".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"HeLLo [a-f]".as_ptr(),
                LvalueRef::bind(&mut __tmp_151),
                {
                    let _a: std_regex_constants_syntax_option_type =
                        16 as std_regex_constants_syntax_option_type;
                    operator_bitor_30(_a, 1 as std_regex_constants_syntax_option_type)
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_152: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_152 = std::slice::from_raw_parts(
                    c"aA".as_ptr(),
                    (0..).take_while(|&i| *(c"aA".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a)\\1".as_ptr(),
                LvalueRef::bind(&mut __tmp_152),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_153: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_153 = std::slice::from_raw_parts(
                    c"xy".as_ptr(),
                    (0..).take_while(|&i| *(c"xy".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"[^X]".as_ptr(),
                LvalueRef::bind(&mut __tmp_153),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_154: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_154 = std::slice::from_raw_parts(
                    c"abC".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abC".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[[:upper:]]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_154),
                1 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_155: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_155 = std::slice::from_raw_parts(
                    c"abC".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abC".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"[A-Z]+".as_ptr(),
                LvalueRef::bind(&mut __tmp_155),
                8 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_156: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_156 = std::slice::from_raw_parts(
                    c"a\nb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a\nb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"^b".as_ptr(),
                LvalueRef::bind(&mut __tmp_156),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_157: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_157 = std::slice::from_raw_parts(
                    c"a\nb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a\nb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"^b".as_ptr(),
                LvalueRef::bind(&mut __tmp_157),
                {
                    let _a: std_regex_constants_syntax_option_type =
                        16 as std_regex_constants_syntax_option_type;
                    operator_bitor_30(_a, 2048 as std_regex_constants_syntax_option_type)
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_158: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_158 = std::slice::from_raw_parts(
                    c"a\nb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a\nb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a$".as_ptr(),
                LvalueRef::bind(&mut __tmp_158),
                {
                    let _a: std_regex_constants_syntax_option_type =
                        16 as std_regex_constants_syntax_option_type;
                    operator_bitor_30(_a, 2048 as std_regex_constants_syntax_option_type)
                },
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_159: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_159 = std::slice::from_raw_parts(
                    c"a\nb".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a\nb".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a$".as_ptr(),
                LvalueRef::bind(&mut __tmp_159),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_160: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_160 = std::slice::from_raw_parts(
                    c"xabbc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"xabbc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a\\(b*\\)c".as_ptr(),
                LvalueRef::bind(&mut __tmp_160),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_161: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_161 = std::slice::from_raw_parts(
                    c"aaa".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"aaa".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a\\{2\\}".as_ptr(),
                LvalueRef::bind(&mut __tmp_161),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_162: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_162 = std::slice::from_raw_parts(
                    c"aa".as_ptr(),
                    (0..).take_while(|&i| *(c"aa".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"\\(a\\)\\1".as_ptr(),
                LvalueRef::bind(&mut __tmp_162),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_163: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_163 = std::slice::from_raw_parts(
                    c"a+".as_ptr(),
                    (0..).take_while(|&i| *(c"a+".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a+".as_ptr(),
                LvalueRef::bind(&mut __tmp_163),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_164 = std::slice::from_raw_parts(
                    c"a|b".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"a|b".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a|b".as_ptr(),
                LvalueRef::bind(&mut __tmp_164),
                32 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_165: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_165 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a\nb".as_ptr(),
                LvalueRef::bind(&mut __tmp_165),
                256 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_166: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_166 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a+\nb".as_ptr(),
                LvalueRef::bind(&mut __tmp_166),
                512 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_167: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_167 = std::slice::from_raw_parts(
                    c"A/".as_ptr(),
                    (0..).take_while(|&i| *(c"A/".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"\\101\\/".as_ptr(),
                LvalueRef::bind(&mut __tmp_167),
                128 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_168: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_168 = std::slice::from_raw_parts(
                    c"abac".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abac".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(a|b)*c".as_ptr(),
                LvalueRef::bind(&mut __tmp_168),
                128 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_169: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_169 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(ab|a)(bc|c)?".as_ptr(),
                LvalueRef::bind(&mut __tmp_169),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_170: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_170 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"(ab|a)(bc|c)?".as_ptr(),
                LvalueRef::bind(&mut __tmp_170),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_171: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_171 = std::slice::from_raw_parts(
                    c"AB\t".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"AB\t".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"\\x41\\u0042\\t".as_ptr(),
                LvalueRef::bind(&mut __tmp_171),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_172: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_172 = std::slice::from_raw_parts(
                    c"A".as_ptr(),
                    (0..).take_while(|&i| *(c"A".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"\\cA".as_ptr(),
                LvalueRef::bind(&mut __tmp_172),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_173: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_173 = std::slice::from_raw_parts(
                    (&[
                        97 as libc::c_char,
                        0 as libc::c_char,
                        98 as libc::c_char,
                        0 as libc::c_char
                    ])
                        .as_ptr(),
                    3_usize
                )
                .to_vec()
                .iter()
                .copied()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>()
            );
            show_124(
                c"\\0".as_ptr(),
                LvalueRef::bind(&mut __tmp_173),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_174: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_174 = std::slice::from_raw_parts(
                    c"\n".as_ptr(),
                    (0..).take_while(|&i| *(c"\n".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c".".as_ptr(),
                LvalueRef::bind(&mut __tmp_174),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_175: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_175 = std::slice::from_raw_parts(
                    c"\n".as_ptr(),
                    (0..).take_while(|&i| *(c"\n".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c".".as_ptr(),
                LvalueRef::bind(&mut __tmp_175),
                64 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_176: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_176 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"".as_ptr(),
                LvalueRef::bind(&mut __tmp_176),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_177: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_177 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a||b".as_ptr(),
                LvalueRef::bind(&mut __tmp_177),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_178: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_178 = std::slice::from_raw_parts(
                    c"x".as_ptr(),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"()".as_ptr(),
                LvalueRef::bind(&mut __tmp_178),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_179: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_179 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"$".as_ptr(),
                LvalueRef::bind(&mut __tmp_179),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_180: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_180 = std::slice::from_raw_parts(
                    c"baa".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"baa".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            show_124(
                c"a*".as_ptr(),
                LvalueRef::bind(&mut __tmp_180),
                16 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_181: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_181 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"^a".as_ptr(),
                LvalueRef::bind(&mut __tmp_181),
                16 as std_regex_constants_syntax_option_type,
                1 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_182: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_182 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a$".as_ptr(),
                LvalueRef::bind(&mut __tmp_182),
                16 as std_regex_constants_syntax_option_type,
                2 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_183: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_183 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"\\ba".as_ptr(),
                LvalueRef::bind(&mut __tmp_183),
                16 as std_regex_constants_syntax_option_type,
                4 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_184: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_184 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"a*".as_ptr(),
                LvalueRef::bind(&mut __tmp_184),
                16 as std_regex_constants_syntax_option_type,
                32 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_185: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_185 = std::slice::from_raw_parts(
                    c"ab".as_ptr(),
                    (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"b".as_ptr(),
                LvalueRef::bind(&mut __tmp_185),
                16 as std_regex_constants_syntax_option_type,
                64 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_186: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_186 = std::slice::from_raw_parts(
                    c"ab".as_ptr(),
                    (0..).take_while(|&i| *(c"ab".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            show_124(
                c"(a)(b)".as_ptr(),
                LvalueRef::bind(&mut __tmp_186),
                2 as std_regex_constants_syntax_option_type,
                0 as std_regex_constants_match_flag_type,
            )
        }
    };
    {
        temporary!(__tmp_188: [ *const libc::c_char ; 39] = ZeroInitialization::zero_init());
        temporary!(__tmp_187: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_187 = CxxInitializerList::new(
                temporary!(
                    __tmp_188 = [
                        c"(".as_ptr(),
                        c")".as_ptr(),
                        c"a)".as_ptr(),
                        c"(a".as_ptr(),
                        c"*a".as_ptr(),
                        c"+".as_ptr(),
                        c"a**".as_ptr(),
                        c"a{".as_ptr(),
                        c"a{1".as_ptr(),
                        c"a{x}".as_ptr(),
                        c"a{2,1}".as_ptr(),
                        c"a{,2}".as_ptr(),
                        c"[".as_ptr(),
                        c"[a".as_ptr(),
                        c"[b-a]".as_ptr(),
                        c"[a-\\d]".as_ptr(),
                        c"[\\d-z]".as_ptr(),
                        c"[[:foo:]]".as_ptr(),
                        c"[[:alpha".as_ptr(),
                        c"[[.foo.]]".as_ptr(),
                        c"[[=foo=]]".as_ptr(),
                        c"\\".as_ptr(),
                        c"\\1".as_ptr(),
                        c"(a\\1)".as_ptr(),
                        c"(?<a)".as_ptr(),
                        c"(?".as_ptr(),
                        c"\\xZ1".as_ptr(),
                        c"\\u12".as_ptr(),
                        c"\\c".as_ptr(),
                        c"a{99999999999}".as_ptr(),
                        c"[[".as_ptr(),
                        c"x{70000}{2}".as_ptr(),
                        c"a??".as_ptr(),
                        c"a{2}{3}".as_ptr(),
                        c"|".as_ptr(),
                        c"(|a)".as_ptr(),
                        c"]".as_ptr(),
                        c"}".as_ptr(),
                        c"{1}".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                39
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut bad: *const libc::c_char = *__begin1;
            {
                temporary!(__tmp_189: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_189 = std::slice::from_raw_parts(
                            c"aaaaaa".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"aaaaaa".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    show_124(
                        bad,
                        LvalueRef::bind(&mut __tmp_189),
                        16 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
        }
    }
    {
        temporary!(__tmp_191: [ *const libc::c_char ; 9] = ZeroInitialization::zero_init());
        temporary!(__tmp_190: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_190 = CxxInitializerList::new(
                temporary!(
                    __tmp_191 = [
                        c"[a-b-c]".as_ptr(),
                        c"[--0]".as_ptr(),
                        c"\\(".as_ptr(),
                        c"\\q".as_ptr(),
                        c"a{1a}".as_ptr(),
                        c"\\)".as_ptr(),
                        c"*a".as_ptr(),
                        c"(*a)".as_ptr(),
                        c"a\\{1".as_ptr(),
                    ]
                ) as *const *const libc::c_char,
                9
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut bad: *const libc::c_char = *__begin1;
            {
                temporary!(__tmp_192: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_192 = std::slice::from_raw_parts(
                            c"b-0(q*a".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"b-0(q*a".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    show_124(
                        bad,
                        LvalueRef::bind(&mut __tmp_192),
                        32 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
            {
                temporary!(__tmp_193: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_193 = std::slice::from_raw_parts(
                            c"b-0(q*a".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"b-0(q*a".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    show_124(
                        bad,
                        LvalueRef::bind(&mut __tmp_193),
                        64 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
            {
                temporary!(__tmp_194: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_194 = std::slice::from_raw_parts(
                            c"b-0(q*a".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"b-0(q*a".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec()
                    );
                    show_124(
                        bad,
                        LvalueRef::bind(&mut __tmp_194),
                        128 as std_regex_constants_syntax_option_type,
                        0 as std_regex_constants_match_flag_type,
                    )
                }
            };
        }
    }
    match ::libcc2rs::catch::<()>(&["St11regex_error"], || unsafe {
        object!(
            r,
            std_basic_regex_char__std_regex_traits_char__::constructor_2(c"a".as_ptr(), {
                let _a: std_regex_constants_syntax_option_type =
                    32 as std_regex_constants_syntax_option_type;
                operator_bitor_30(_a, 128 as std_regex_constants_syntax_option_type)
            })
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_regex_error>("St11regex_error") {
                let e: *mut std_regex_error = __thrown;
                libc::printf(
                    c"%s\n".as_ptr() as *const libc::c_char,
                    std_runtime_error::what_virtual(LvalueRef::bind(&raw const (*e).__base)),
                );
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
}
pub unsafe fn advance_by_125(
    it: LvalueRef<RandomAccessIterator<libc::c_char>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_by_126(
    it: LvalueRef<*const libc::c_char>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_by_127(
    it: LvalueRef<*const i32>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const i32;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_128(it: LvalueRef<RandomAccessIterator<libc::c_char>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_by_125(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_129(it: LvalueRef<*const libc::c_char>, mut n: i64) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    advance_by_126(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_130(it: LvalueRef<*const i32>, mut n: i64) {
    let it = it.as_ptr() as *mut *const i32;
    advance_by_127(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_131(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_between_132(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_between_133(
    mut first: *const i32,
    mut last: *const i32,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_105(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        temporary!(__tmp_195: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_196: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_195,
                Constructor::construct(&raw mut __tmp_195, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_196,
                Constructor::construct(&raw mut __tmp_196, ((last).bind_lvalue_const(),))
            );
            distance_between_131(
                ParameterObject::bind(&mut __tmp_195),
                ParameterObject::bind(&mut __tmp_196),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_119(mut first: *const libc::c_char, mut last: *const libc::c_char) -> isize {
    return distance_between_132(first, last, RandomAccessIteratorTag);
}
pub unsafe fn distance_121(mut first: *const i32, mut last: *const i32) -> isize {
    return distance_between_133(first, last, RandomAccessIteratorTag);
}
pub unsafe fn next_110(
    __return: *mut RandomAccessIterator<libc::c_char>,
    it: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut n: isize,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_128(LvalueRef::bind(it), n as i64);
    Constructor::construct(__return, ((it).bind_rvalue(),));
    return;
}
pub unsafe fn next_112(mut it: *const libc::c_char, mut n: isize) -> *const libc::c_char {
    advance_129(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn next_114(mut it: *const i32, mut n: isize) -> *const i32 {
    advance_130(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn allocator_max_size_134(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_135(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_136(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_137(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> usize {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    return   (   (   ( - 1_i32 as usize ) as usize   ) . wrapping_div ( 2_usize ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   ;
}
pub unsafe fn allocator_max_size_138(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std___cpp2rust_regex_matcher_std_regex_traits_char__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_139(
    _a0: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
        >() as u64) as usize;
}
pub unsafe fn allocator_max_size_140(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_141(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_max_size_142(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_143(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_144(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_145(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_146(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_regex_state>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_147(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_148(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_149(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_sub_match_const_char_ptr_>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_150(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_sub_match_const_wchar_t_ptr_>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_151(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >>,
) -> usize {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    return   (   (   ( - 1_i32 as usize ) as usize   ) . wrapping_div ( 2_usize ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>() as u64   ) as usize   ;
}
pub unsafe fn allocator_max_size_152(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_153(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_154(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_155(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_construct_156(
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
pub unsafe fn allocator_construct_157(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: RvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_158(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_159(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *const u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_160(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<Const<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_161(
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
pub unsafe fn allocator_construct_162(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_163(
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
pub unsafe fn allocator_construct_164(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    args: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let args = args.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
        let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_165(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
    args: LvalueRef<Const<std___cpp2rust_regex_state>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_state;
    {
        let __p: *mut std___cpp2rust_regex_state = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_166(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ =
            (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_167(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_168(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_169(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: LvalueRef<Const<u64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *const u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_170(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
    args: LvalueRef<Const<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    let args =
        args.as_ptr() as *const std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
    {
        let __p: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_171(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
    args: LvalueRef<Const<std_sub_match_const_char_ptr_>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    let args = args.as_ptr() as *const std_sub_match_const_char_ptr_;
    {
        let __p: *mut std_sub_match_const_char_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_172(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
    args: LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let args = args.as_ptr() as *const std_sub_match_const_wchar_t_ptr_;
    {
        let __p: *mut std_sub_match_const_wchar_t_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_173(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    args: LvalueRef<
        Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let args =  args.as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
    {
        let __p: *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_174(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_175(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i64);
        __p
    };
}
pub unsafe fn allocator_construct_176(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_177(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_178(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_179(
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
pub unsafe fn allocator_construct_180(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *mut u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_181(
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
pub unsafe fn allocator_construct_182(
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
pub unsafe fn allocator_construct_183(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let args = args.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
        let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_184(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
    args: RvalueRef<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_state;
    {
        let __p: *mut std___cpp2rust_regex_state = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_185(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_186(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_187(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_188(
    _a0: LvalueRef<CxxAllocator<u64>>,
    mut object: *mut u64,
    args: RvalueRef<u64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
    let args = args.as_ptr() as *mut u64;
    {
        let __p: *mut u64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_189(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
    args: RvalueRef<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence;
    {
        let __p: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_190(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
    args: RvalueRef<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    let args = args.as_ptr() as *mut std_sub_match_const_char_ptr_;
    {
        let __p: *mut std_sub_match_const_char_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_191(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
    args: RvalueRef<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let args = args.as_ptr() as *mut std_sub_match_const_wchar_t_ptr_;
    {
        let __p: *mut std_sub_match_const_wchar_t_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_192(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    args: RvalueRef<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let args = args.as_ptr()
        as *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___;
    {
        let __p: *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_193(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let args =  args.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_194(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    let args =  args.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_195(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_196(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_197(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_198(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_199(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_200(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_201(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_202(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_203(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_204(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_205(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_206(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_207(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_208(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
}
pub unsafe fn allocator_destroy_209(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_210(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut object: *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
}
pub unsafe fn allocator_destroy_211(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
}
pub unsafe fn allocator_destroy_212(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_destroy_213(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_214(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
}
pub unsafe fn allocator_destroy_215(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_216(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * object ) ) , ) ;
}
pub unsafe fn allocator_destroy_217(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
}
pub unsafe fn allocator_destroy_218(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_219(_a0: LvalueRef<CxxAllocator<u64>>, mut object: *mut u64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
}
pub unsafe fn allocator_destroy_220(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
}
pub unsafe fn allocator_destroy_221(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
}
pub unsafe fn allocator_destroy_222(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
}
pub unsafe fn allocator_destroy_223(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
}
pub unsafe fn allocator_destroy_224(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
}
pub unsafe fn allocator_destroy_225(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
}
pub unsafe fn allocator_destroy_226(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
}
pub unsafe fn throwing_allocator_allocate_227(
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
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_229(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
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
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_230(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}pub unsafe fn throwing_allocator_allocate_231 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >, mut n : usize , mut _a2 : *const ::libc::c_void , ) -> *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture{
    let self_ =  self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    if   ( n ) > (   (   9223372036854775807_usize as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   )   { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "std::bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new( base_ptr!(__p, __base) as *mut std_bad_alloc  )), ("St9exception", |__p| Box::new( base_ptr!(__p, __base.__base) as *mut std_exception  )), ]) ;
}
    if   ( n ) > (   (   (   ( 1_usize ) << ( 47 )   ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   )   { throwing___throw_bad_alloc_228 ( ) ;
}
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_232(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_matcher_std_regex_traits_char__,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_matcher_std_regex_traits_char__,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_233(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_compiler_std_regex_traits_char___sequence {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_compiler_std_regex_traits_char___sequence,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_234(
    self_: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_235(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<bool>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<bool>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_236(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_237(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<u32>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<u32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_238(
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
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_239(
    self_: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_240(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_state {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_regex_state>() as u64)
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
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_regex_state>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std___cpp2rust_regex_state> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing_allocator_allocate_241(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_242(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<u64>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<u64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_243(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match_const_char_ptr_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_sub_match_const_char_ptr_>() as u64)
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
            .wrapping_div(::std::mem::size_of::<std_sub_match_const_char_ptr_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std_sub_match_const_char_ptr_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing_allocator_allocate_244(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match_const_wchar_t_ptr_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std_sub_match_const_wchar_t_ptr_>() as u64)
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
            .wrapping_div(::std::mem::size_of::<std_sub_match_const_wchar_t_ptr_>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<std_sub_match_const_wchar_t_ptr_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}pub unsafe fn throwing_allocator_allocate_245 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >, mut n : usize , mut _a2 : *const ::libc::c_void , ) -> *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame{
    let self_ =  self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    if   ( n ) > (   (   9223372036854775807_usize as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>() as u64   ) as usize   )   { ::libcc2rs::throw_unsafe({ let __p: *mut std_bad_array_new_length  = Box::leak(Box::new(<std_bad_array_new_length >::zero_init())); std_bad_array_new_length::constructor_1(__p) ;
__p } , "std::bad_array_new_length", [("St20bad_array_new_length", |__p| Box::new(__p)), ("St9bad_alloc", |__p| Box::new( base_ptr!(__p, __base) as *mut std_bad_alloc  )), ("St9exception", |__p| Box::new( base_ptr!(__p, __base.__base) as *mut std_exception  )), ]) ;
}
    if   ( n ) > (   (   (   ( 1_usize ) << ( 47 )   ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>() as u64   ) as usize   )   { throwing___throw_bad_alloc_228 ( ) ;
}
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn throwing_allocator_allocate_246(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_247(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_248(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_249(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >() as u64) as usize)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_11(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_9(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_228() {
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
pub unsafe fn throwing___throw_bad_array_new_length_250() {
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
pub unsafe fn checked_array_size_10(mut n: usize) -> usize {
    if (n) > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_array_new_length_250();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)) >> (47)) != (0_u64) {
        throwing___throw_bad_alloc_228();
    }
    return n;
}
pub unsafe fn allocator_operator_EqualEqual_251(
    _a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_252(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_253(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<u32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_254(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<bool>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_255(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_256(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_257(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_258(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> bool {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let _a1 =
        _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_259(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_260(
    _a0: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
    _a1: LvalueRef<
        Const<CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>>,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_compiler_std_regex_traits_char___sequence>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_261(
    _a0: LvalueRef<Const<CxxAllocator<u64>>>,
    _a1: LvalueRef<Const<CxxAllocator<u64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<u64>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_262(
    _a0: LvalueRef<Const<CxxAllocator<i64>>>,
    _a1: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i64>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_263(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_264(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_265(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_266(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> bool {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let _a1 =  _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_267(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_268(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_269(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    return true;
}
pub unsafe fn basic_string_construct_72(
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
                let mut __tmp_197 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_197);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_270(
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
                let mut __tmp_198 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_198);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_assign_80(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        (*self_).clear();
        (*self_).push(0)
    };
    return LvalueRef::bind({
        (*self_).splice(
            (*self_).len() - 1..(*self_).len() - 1,
            ::std::vec::from_elem(c, (n) as usize),
        );
        &raw mut (*self_)
    });
}
pub unsafe fn basic_string_assign_82(
    self_: LvalueRef<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_200: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_201: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_202: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_199: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_) = std::mem::replace(
                &mut (*(temporary!(__tmp_199, {
                    temporary!(
                        __tmp_200,
                        Constructor::construct(&raw mut __tmp_200, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_201,
                        Constructor::construct(&raw mut __tmp_201, ((last).bind_lvalue_const(),))
                    );
                    temporary!(__tmp_202 = CxxAllocator::zero_init());
                    basic_string_construct_270(
                        &raw mut __tmp_199,
                        ParameterObject::bind(&mut __tmp_200),
                        ParameterObject::bind(&mut __tmp_201),
                        LvalueRef::bind(&mut __tmp_202),
                    )
                }))),
                vec![0],
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_lt_8(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn check_memory_of_vector_271(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
}
pub unsafe fn check_memory_of_vector_272(mut n: usize) {
    if   ( n ) > (   (   (   ( 1_usize ) << ( 47 )   ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   )   { throwing___throw_bad_alloc_228 ( ) ;
}
}
pub unsafe fn check_memory_of_vector_273(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<i32>() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
}
pub unsafe fn check_memory_of_vector_274(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
}
pub unsafe fn check_memory_of_vector_275(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64) as usize)
    {
        throwing___throw_bad_alloc_228();
    }
}
pub unsafe fn throwing_vector_construct_115(
    __return: *mut CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) {
    let allocator =  allocator.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    if   ( n ) > (   (   9223372036854775807_usize as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   )   { throwing___throw_length_error_11 ( c"cannot create std::vector larger than max_size()" .as_ptr() , ) ;
}
    check_memory_of_vector_272(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_construct_116(
    __return: *mut CxxVector<i64>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i64>() as u64)
            as usize)
    {
        throwing___throw_length_error_11(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_271(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_construct_117(
    __return: *mut CxxVector<i32>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<i32>() as u64)
            as usize)
    {
        throwing___throw_length_error_11(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_273(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_construct_118(
    __return: *mut CxxVector<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    >,
    mut n: usize,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64) as usize)
    {
        throwing___throw_length_error_11(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_274(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_construct_120(
    __return: *mut CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    mut n: usize,
    allocator: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) {
    let allocator = allocator.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64) as usize)
    {
        throwing___throw_length_error_11(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_275(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_81(
    self_: LvalueRef<CxxVector<i64>>,
    mut n: usize,
    value: LvalueRef<Const<i64>>,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<i64>;
    let value = value.as_ptr() as *const i64;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_11(c"vector::_M_fill_insert".as_ptr());
    }
    check_memory_of_vector_271(n);
    CxxVector::resize_value((self_).bind_lvalue(), n, (value).bind_lvalue_const());
}
impl Swappable for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type IndirectionResult = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let a = a.as_ptr() as *const Self;
        LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ ) ) )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Swappable for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type IndirectionResult = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let a = a.as_ptr() as *const Self;
        LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ ) ) )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Swappable for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type IndirectionResult = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , __return , 0 , ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_regex_state {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_compiler_std_regex_traits_char___sequence
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_char_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_wchar_t_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<()> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_state {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_compiler_std_regex_traits_char___sequence
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_char_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_wchar_t_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::constructor_6(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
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
pub struct std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    __empty: EmptyObject,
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_4);
    std::cell::LazyCell::force(&*&raw const icase_17);
    std::cell::LazyCell::force(&*&raw const nosubs_18);
    std::cell::LazyCell::force(&*&raw const collate_19);
    std::cell::LazyCell::force(&*&raw const ECMAScript_20);
    std::cell::LazyCell::force(&*&raw const basic_21);
    std::cell::LazyCell::force(&*&raw const extended_22);
    std::cell::LazyCell::force(&*&raw const awk_23);
    std::cell::LazyCell::force(&*&raw const grep_24);
    std::cell::LazyCell::force(&*&raw const egrep_25);
    std::cell::LazyCell::force(&*&raw const multiline_26);
    std::cell::LazyCell::force(&*&raw const __multiline_27);
    std::cell::LazyCell::force(&*&raw const __polynomial_28);
    std::cell::LazyCell::force(&*&raw const match_default_31);
    std::cell::LazyCell::force(&*&raw const match_not_bol_32);
    std::cell::LazyCell::force(&*&raw const match_not_eol_33);
    std::cell::LazyCell::force(&*&raw const match_not_bow_34);
    std::cell::LazyCell::force(&*&raw const match_not_eow_35);
    std::cell::LazyCell::force(&*&raw const match_not_null_36);
    std::cell::LazyCell::force(&*&raw const match_continuous_37);
    std::cell::LazyCell::force(&*&raw const match_prev_avail_38);
    std::cell::LazyCell::force(&*&raw const format_default_39);
    std::cell::LazyCell::force(&*&raw const error_collate_45);
    std::cell::LazyCell::force(&*&raw const error_ctype_46);
    std::cell::LazyCell::force(&*&raw const error_escape_47);
    std::cell::LazyCell::force(&*&raw const error_backref_48);
    std::cell::LazyCell::force(&*&raw const error_brack_49);
    std::cell::LazyCell::force(&*&raw const error_paren_50);
    std::cell::LazyCell::force(&*&raw const error_brace_51);
    std::cell::LazyCell::force(&*&raw const error_badbrace_52);
    std::cell::LazyCell::force(&*&raw const error_range_53);
    std::cell::LazyCell::force(&*&raw const error_space_54);
    std::cell::LazyCell::force(&*&raw const error_badrepeat_55);
    std::cell::LazyCell::force(&*&raw const error_complexity_56);
    std::cell::LazyCell::force(&*&raw const error_stack_57);
    std::cell::LazyCell::force(&*&raw const upper_59);
    std::cell::LazyCell::force(&*&raw const lower_60);
    std::cell::LazyCell::force(&*&raw const alpha_61);
    std::cell::LazyCell::force(&*&raw const digit_62);
    std::cell::LazyCell::force(&*&raw const xdigit_63);
    std::cell::LazyCell::force(&*&raw const space_64);
    std::cell::LazyCell::force(&*&raw const print_65);
    std::cell::LazyCell::force(&*&raw const graph_66);
    std::cell::LazyCell::force(&*&raw const cntrl_67);
    std::cell::LazyCell::force(&*&raw const punct_68);
    std::cell::LazyCell::force(&*&raw const alnum_69);
    std::cell::LazyCell::force(&*&raw const blank_70);
    std::cell::LazyCell::force(&*&raw const underscore_71);
}
