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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __locale_struct {
    pub __locales: [*mut __locale_data; 13],
    pub __ctype_b: *const u16,
    pub __ctype_tolower: *const i32,
    pub __ctype_toupper: *const i32,
    pub __names: [*const libc::c_char; 13],
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_lock {
    locked_: *mut bool,
}
impl std___cpp2rust_lock {
    pub unsafe fn constructor_1(this: *mut Self, locked: LvalueRef<bool>) {
        let locked = locked.as_ptr() as *mut bool;
        (&raw mut (*this).locked_).write(locked);
        'loop_: while ::libcc2rs::atomic_exchange_unsafe((*this).locked_, true) {
            libc::sched_yield();
        }
    }
}
impl Destructible for std___cpp2rust_lock {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_lock;
        ::libcc2rs::atomic_store_unsafe((*this).locked_, false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_fpos___mbstate_t_ {
    offset_: i64,
    state_: __mbstate_t,
}
impl std_fpos___mbstate_t_ {
    pub unsafe fn constructor_2(this: *mut Self, mut offset: i64) {
        (&raw mut (*this).offset_).write(offset);
        (&raw mut (*this).state_).write(<__mbstate_t>::default());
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
pub struct std_bad_cast {
    pub __base: std_exception,
}
impl std_bad_cast {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_bad_cast>(c"St8bad_cast"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_bad_cast>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_bad_cast, __base) as *mut std_bad_cast;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_bad_cast::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_bad_cast,
                __base
            ) as *const std_bad_cast))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_bad_cast>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_bad_cast,
            __base
        ) as *const std_exception))
    }
}
impl std_bad_cast {
    unsafe fn delete_virtual(__p: *mut std_bad_cast) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_bad_cast {
    unsafe fn destroy_virtual(this: LvalueRef<std_bad_cast>) {
        let __p = this.as_ptr() as *mut std_bad_cast;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_bad_cast {
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_bad_cast;
        return c"std::bad_cast".as_ptr();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_bad_cast>>) {
        let _a0 = _a0.as_ptr() as *const std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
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
impl std_reverse_iterator_wchar_t_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_;
        let mut position: *mut i32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_wchar_t_ptr_> {
        let this = this.as_ptr() as *mut std_reverse_iterator_wchar_t_ptr_;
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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let base = base.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<libc::c_char> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        object!(position, RandomAccessIterator<libc::c_char>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_0(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_wchar_t_ptr_>>,
) -> bool {
    let a = a.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_;
    let b = b.as_ptr() as *const std_reverse_iterator_wchar_t_ptr_;
    return (std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind(&raw const (*a))))
        != (std_reverse_iterator_wchar_t_ptr_::base(LvalueRef::bind(&raw const (*b))));
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  ;
    return {
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_2, __tmp_4,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_2 ).bind_lvalue_const(), (__tmp_4 ).bind_lvalue_const()); __r} } }
    };
}
pub static mut in_place_index_3: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_copied_4(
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
pub unsafe fn __cpp2rust_same_allocator_5(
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
pub unsafe fn __cpp2rust_takes_memory_6(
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
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_8(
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
pub unsafe fn __cpp2rust_copy_allocator_9(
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_3(
        this: *mut Self,
        mut first: std_reverse_iterator_wchar_t_ptr_,
        mut last: std_reverse_iterator_wchar_t_ptr_,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_class_std_reverse_iterator_wchar_t_ptr__void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_11: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_12(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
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
    };
    return;
}
pub unsafe fn operator_eq_13(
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
pub unsafe fn operator_le_14(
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
pub type anon_15 = usize;
pub const anon_15___local: anon_15 = 3;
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
            temporary!(__tmp_6: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_6, __cpp2rust_copied_4 ( &raw mut __tmp_6 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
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
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn operator_assign_19(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_75(
                LvalueRef::bind(this),
                chars,
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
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
    pub unsafe fn rbegin_28(this: LvalueRef<Self>) -> std_reverse_iterator_wchar_t_ptr_ {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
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
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let mut __v: std_reverse_iterator_wchar_t_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_wchar_t_ptr_::constructor_2(&raw mut __v, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) ) ;
            __v
        };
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
        return if ((*this).capacity_) > (anon_15___local as usize) {
            (*this).capacity_
        } else {
            anon_15___local as usize
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > ((*this).capacity_) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , n , ) ;
        }
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn operator_index_48(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & mut ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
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
    pub unsafe fn operator_add_assign_65(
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
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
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
                __cpp2rust_takes_memory_6(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                    __cpp2rust_move_allocator_7(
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
    pub unsafe fn assign_75(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = chars ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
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
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::substr".as_ptr(),
        );
        {
            temporary!(__tmp_7: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) , LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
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
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_8: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_8 = 0_i32);
                char_traits_eq_16(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_8),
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
                        char_traits_lt_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*b.offset((i) as isize));
                        let _b: *const i32 = &(*a.offset((i) as isize));
                        char_traits_lt_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __concat(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut a: *const i32,
        mut a_n: usize,
        mut b: *const i32,
        mut b_n: usize,
    ) {
        let string: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = __return as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::reserve_44(
            LvalueRef::bind(&raw mut (*string)),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            a,
            a_n,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            b,
            b_n,
        );
        _returned_string.release();
        return;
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
            __cpp2rust_same_allocator_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
        ))) && ((n) > (anon_15___local as usize))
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
    pub unsafe fn append_61_class_std_reverse_iterator_wchar_t_ptr__void(
        this: LvalueRef<Self>,
        mut first: std_reverse_iterator_wchar_t_ptr_,
        mut last: std_reverse_iterator_wchar_t_ptr_,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while {
            let _a: *const std_reverse_iterator_wchar_t_ptr_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   * ((std_reverse_iterator_wchar_t_ptr_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut i32 )   , ) ;
            }
            std_reverse_iterator_wchar_t_ptr_::operator_inc_8(LvalueRef::bind(&raw mut first));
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
                __cpp2rust_replaces_allocator_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                __cpp2rust_copy_allocator_9(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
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
pub unsafe fn __cpp2rust_locale_lock_19() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_20)));
}
pub static mut none_21: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_22: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_23: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_24: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_25: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_28: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (6)) - (1) });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_locale_facet {
    pub __vptr: VPtr<std_locale_facet_VTable>,
    references_: usize,
}
pub struct std_locale_facet_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_locale_facet, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_locale_facet),
    pub __destroy: unsafe fn(*mut std_locale_facet),
}
impl std_locale_facet {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_locale_facet>(c"NSt6locale5facetE"),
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
    };
}
impl std_locale_facet {
    unsafe fn delete_virtual(__p: *mut std_locale_facet) {
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn destroy_virtual(this: LvalueRef<std_locale_facet>) {
        let __p = this.as_ptr() as *mut std_locale_facet;
        let __p = __p as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_locale_facet {
    unsafe fn constructor_2(this: *mut Self, mut references: usize) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
        (&raw mut (*this).references_)
            .write(if (references) != (0_usize) { 1 } else { 0 } as usize);
    }
}
impl Destructible for std_locale_facet {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale_facet;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_locale_facet::__VTABLE_0));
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
pub struct std_locale___category {
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_locale_id {
    index_: usize,
    category_: i32,
}
impl std_locale_id {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut category: std_locale___category) {
        (&raw mut (*this).index_).write(0_usize);
        (&raw mut (*this).category_).write(category.value);
    }
    pub unsafe fn __index(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_locale_id;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_29)).prefix_inc();
        }
        return (*this).index_;
    }
    pub unsafe fn __get_category(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_locale_id;
        return (*this).category_;
    }
}
impl Default for std_locale_id {
    fn default() -> Self {
        unsafe {
            std_locale_id {
                index_: 0_usize,
                category_: (0 as i32),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_locale {
    impl__: *mut std___cpp2rust_locale_impl,
}
impl std_locale {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).impl__).write(std::ptr::null_mut());
        let global: *const std_locale = (__cpp2rust_global_locale_30()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
            ))
        );
        (*this).impl__ = (*global).impl__;
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_2(this: *mut Self, other: LvalueRef<Const<std_locale>>) {
        let other = other.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write((*other).impl__);
        {
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
    }
    pub unsafe fn constructor_3(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).impl__).write(std___cpp2rust_locale_impl::make(name));
    }
    pub unsafe fn constructor_4(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_3(this, (*name).as_ptr());
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        mut name: *const libc::c_char,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        {
            temporary!(__tmp_9: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_9,
                    std_locale::constructor_3(&raw mut __tmp_9, name)
                )),
                categories,
            )
        };
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale::constructor_5(this, LvalueRef::bind(other), (*name).as_ptr(), categories);
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        one: LvalueRef<Const<std_locale>>,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        let one = one.as_ptr() as *const std_locale;
        (&raw mut (*this).impl__).write({
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_2(__p, LvalueRef::bind(&(*(*other).impl__)));
            __p
        });
        {
            let _other: *const std___cpp2rust_locale_impl = &(*(*one).impl__);
            std___cpp2rust_locale_impl::replace(
                LvalueRef::bind(&raw mut (*(*this).impl__)),
                LvalueRef::bind(_other),
                categories,
            )
        };
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_locale>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_locale;
        let other = other.as_ptr() as *const std_locale;
        return !(std_locale::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(other),
        ));
    }
}
impl CopyAssignable for std_locale {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *const std_locale));
        this
    }
}
impl MoveAssignable for std_locale {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        std_locale::copy_assign(this, LvalueRef::bind(src.as_ptr() as *mut std_locale));
        this
    }
}
pub unsafe fn __cpp2rust_is_classic_31(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
    let name = name.as_ptr() as *const Vec<libc::c_char>;
    return ((*name) == {
        std::slice::from_raw_parts(
            c"C".as_ptr(),
            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec()
    }) || ((*name) == {
        std::slice::from_raw_parts(
            c"POSIX".as_ptr(),
            (0..)
                .take_while(|&i| *(c"POSIX".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec()
    });
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std___cpp2rust_c_locale {
    locale_: *mut __locale_struct,
    old_: *mut __locale_struct,
    is_valid_: bool,
}
impl std___cpp2rust_c_locale {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut category: i32,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).locale_).write(std::ptr::null_mut());
        (&raw mut (*this).old_).write(uselocale_foreign(std::ptr::null_mut()));
        (&raw mut (*this).is_valid_).write(true);
        if (((*this).old_) == (-1_i64 as *mut __locale_struct))
            && (basic_string_operator_EqualEqual_32(
                (libc::setlocale(category, std::ptr::null())).cast_const(),
                LvalueRef::bind(name),
            ))
        {
            return;
        }
        (*this).locale_ = duplocale_foreign((*this).old_);
        let mut changed: *mut __locale_struct = newlocale_foreign(
            if (category) == (6) {
                ((((((((((((1) << (0)) | ((1) << (1))) | ((1) << (2))) | ((1) << (3)))
                    | ((1) << (4)))
                    | ((1) << (5)))
                    | ((1) << (7)))
                    | ((1) << (8)))
                    | ((1) << (9)))
                    | ((1) << (10)))
                    | ((1) << (11)))
                    | ((1) << (12))
            } else {
                (1) << (category)
            },
            (*name).as_ptr(),
            (*this).locale_,
        );
        (*this).is_valid_ = !((changed).is_null());
        if (*this).is_valid_ {
            (*this).locale_ = changed;
        }
        uselocale_foreign((*this).locale_);
    }
    pub unsafe fn is_valid(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_c_locale;
        return (*this).is_valid_;
    }
}
impl Destructible for std___cpp2rust_c_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_c_locale;
        if !(((*this).locale_).is_null()) {
            uselocale_foreign((*this).old_);
            freelocale_foreign((*this).locale_);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_locale_facet {
    pub facet: *const std_locale_facet,
    pub category: i32,
    pub is_made: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_locale_impl {
    pub references: usize,
    pub is_named: bool,
    pub facets: CxxVector<std___cpp2rust_locale_facet>,
    pub names: CxxVector<Vec<libc::c_char>>,
}
impl std___cpp2rust_locale_impl {
    pub unsafe fn constructor_1(this: *mut Self, name: LvalueRef<Const<Vec<libc::c_char>>>) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write(true);
        Constructor::construct(&raw mut (*this).facets, (64_usize,));
        Constructor::construct(
            &raw mut (*this).names,
            (7_usize, (name).bind_lvalue_const()),
        );
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write((*other).is_named);
        Constructor::construct(&raw mut (*this).facets, ());
        Constructor::construct(
            &raw mut (*this).names,
            ((&(*other).names).bind_lvalue_const(),),
        );
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
            ))
        );
        CopyAssignable::copy_assign(
            (&mut (*this).facets).bind_lvalue(),
            (&(*other).facets).bind_lvalue_const(),
        )
        .as_ptr();
        {
            let mut __begin2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).begin();
            let mut __end2: RandomAccessIterator<std___cpp2rust_locale_facet> =
                ((*this).facets).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut std___cpp2rust_locale_facet = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut std___cpp2rust_locale_facet));
                std___cpp2rust_locale_impl::acquire((*it).facet);
            }
        }
    }
    pub unsafe fn acquire(mut facet: *const std_locale_facet) {
        if !((facet).is_null()) {
            {
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release(mut facet: *const std_locale_facet) {
        if (!((facet).is_null()))
            && (({
                let __p = &mut (*(&raw const (*facet).references_).cast_mut()) as *mut usize;
                let __a = 1_usize;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
            }) == (0_usize))
        {
            {
                let __p = facet;
                if !__p.is_null() {
                    let __p = __p as *mut std_locale_facet;
                    let __f = (*__p).__vptr.get().__delete;
                    __f(__p);
                }
            };
        }
    }
    pub unsafe fn set(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
        mut is_made: bool,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        if (index) >= (((*this).facets).size()) {
            CxxVector::resize(
                (&mut (*this).facets).bind_lvalue(),
                (index).wrapping_add(1_usize),
            );
        }
        std___cpp2rust_locale_impl::acquire(facet);
        let mut old: *const std_locale_facet = (*((*this).facets).element(index)).facet;
        (*((*this).facets).element(index)).facet = facet;
        (*((*this).facets).element(index)).category = category;
        (*((*this).facets).element(index)).is_made = is_made;
        std___cpp2rust_locale_impl::release(old);
    }
    pub unsafe fn add(
        this: LvalueRef<Self>,
        mut index: usize,
        mut facet: *const std_locale_facet,
        mut category: i32,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        std___cpp2rust_locale_impl::acquire(facet);
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
                ))
            );
            if (index) >= (((*this).facets).size()) {
                CxxVector::resize(
                    (&mut (*this).facets).bind_lvalue(),
                    (index).wrapping_add(1_usize),
                );
            }
            if ((*((*this).facets).element(index)).facet).is_null() {
                (*((*this).facets).element(index)).facet = facet;
                (*((*this).facets).element(index)).category = category;
                (*((*this).facets).element(index)).is_made = true;
                return facet;
            }
        }
        std___cpp2rust_locale_impl::release(facet);
        return std___cpp2rust_locale_impl::find(LvalueRef::bind((this).cast_const()), index);
    }
    pub unsafe fn find(this: LvalueRef<Const<Self>>, mut index: usize) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
            ))
        );
        return if (index) < (((*this).facets).size()) {
            (*((*this).facets).element(index)).facet
        } else {
            std::ptr::null()
        };
    }
    pub unsafe fn replace(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
        mut categories: i32,
    ) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        object!(
            copy,
            std___cpp2rust_locale_impl::constructor_2(LvalueRef::bind(other))
        );
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    if (((*((*this).facets).element(i)).category) & (categories)) != (0) {
                        std___cpp2rust_locale_impl::set(
                            LvalueRef::bind(this),
                            i,
                            std::ptr::null(),
                            0 as i32,
                            false,
                        );
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 1_usize;
            'loop_: while (i) < ((copy.facets).size()) {
                'for_body: {
                    if (((*(copy.facets).element(i)).category) & (categories)) != (0) {
                        {
                            let _index: usize = i;
                            let _facet: *const std_locale_facet = (*(copy.facets).element(i)).facet;
                            let _category: i32 = (*(copy.facets).element(i)).category;
                            let _is_made: bool = (*(copy.facets).element(i)).is_made;
                            std___cpp2rust_locale_impl::set(
                                LvalueRef::bind(this),
                                _index,
                                _facet,
                                _category,
                                _is_made,
                            )
                        };
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).is_named = ((*this).is_named) && ((*other).is_named);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (6) {
                'for_body: {
                    if ((categories) & ((1) << (i))) != (0) {
                        match (
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                        ) {
                            (__tmp_10, __tmp_11) => {
                                (*__tmp_10) = (*__tmp_11).clone();
                            }
                        };
                    }
                }
                i.prefix_inc();
            }
        }
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std___cpp2rust_locale_impl;
        let mut same: bool = true;
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*this).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *const Vec<libc::c_char> =
                    &(*((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const Vec<libc::c_char>));
                same = (same) && ((&(*it)) == (&(*((*this).names).element(0_usize))));
            }
        }
        if (!((*this).is_named)) || (same) {
            __return.write(if (*this).is_named {
                (*((*this).names).element(0_usize)).clone()
            } else {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            return;
        }
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (12) {
                'for_body: {
                    if (i) != (0) {
                        {
                            (result).append_chars(&[';' as libc::c_char]);
                        };
                    }
                    {
                        let mut __tmp_12 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_33))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_12, libc::strlen(__tmp_12)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_34))
                                    [(i) as usize]
                            } else {
                                6
                            } as usize))
                            .chars(),
                        );
                    };
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    pub unsafe fn make(mut name: *const libc::c_char) -> *mut std___cpp2rust_locale_impl {
        if (name).is_null() {
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_runtime_error =
                        Box::leak(Box::new(<std_runtime_error>::zero_init()));
                    std_runtime_error::constructor_2(
                        __p,
                        c"locale::locale null not valid".as_ptr(),
                    );
                    __p
                },
                "runtime_error",
                [
                    ("St13runtime_error", |__p| Box::new(__p)),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_exception)
                    }),
                ],
            );
        }
        let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
            name,
            (0..).take_while(|&i| *(name).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_text = DestroyGuard::new(&raw mut text);
        let mut impl_: *mut std___cpp2rust_locale_impl = {
            let __p: *mut std___cpp2rust_locale_impl =
                Box::leak(Box::new(<std___cpp2rust_locale_impl>::zero_init()));
            std___cpp2rust_locale_impl::constructor_1(__p, LvalueRef::bind(&text));
            __p
        };
        if (text).len() <= 1 {
            object!(other, Vec<libc::c_char>, |other| {
                temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_13 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_13),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_14 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_14),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                                temporary!(
                                    __tmp_17,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_17).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_17,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_35,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_17).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_15, __tmp_16) => {
                                    (*__tmp_15) = std::mem::replace(&mut (*__tmp_16), vec![0]);
                                }
                            }
                        };
                    }
                    i.prefix_inc();
                }
            }
        } else if ((text).find_chars(&['=' as libc::c_char], 0_usize)) != (usize::MAX) {
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (6) {
                    'for_body: {
                        let mut begin: usize = {
                            temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_18 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_19 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_35,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_19,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_19).add(i) != 0)
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec()
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c"=".as_ptr(),
                                            (0..)
                                                .position(|i| *(c"=".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    }
                                ))
                                .chars(),
                                0_usize,
                            )
                        };
                        if (begin) != (usize::MAX) {
                            begin = ((text).find_chars(&['=' as libc::c_char], begin))
                                .wrapping_add(1_usize);
                            let mut end: usize = (text).find_chars(&[';' as libc::c_char], begin);
                            {
                                temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                    temporary!(
                                        __tmp_22 = {
                                            let __range = (begin)
                                                ..::std::cmp::min(
                                                    (begin).saturating_add(
                                                        if (end) == (usize::MAX) {
                                                            usize::MAX
                                                        } else {
                                                            (end).wrapping_sub(begin)
                                                        },
                                                    ),
                                                    (text).len() - 1,
                                                );
                                            let mut __tmp1 = (text)[__range].to_vec();
                                            __tmp1.push(0);
                                            __tmp1
                                        }
                                    ) as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_20, __tmp_21) => {
                                        (*__tmp_20) = std::mem::replace(&mut (*__tmp_21), vec![0]);
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match (
                &mut *((*impl_).names).element(6_usize) as *mut Vec<libc::c_char>,
                &mut *((*impl_).names).element(0_usize) as *const Vec<libc::c_char>,
            ) {
                (__tmp_23, __tmp_24) => {
                    (*__tmp_23) = (*__tmp_24).clone();
                }
            };
        }
        {
            let mut __begin2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).begin();
            let mut __end2: RandomAccessIterator<Vec<libc::c_char>> = ((*impl_).names).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let it: *mut Vec<libc::c_char> = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr()
                    as *mut Vec<libc::c_char>));
                if __cpp2rust_is_classic_31(LvalueRef::bind(it)) {
                    {
                        let mut __s = ::std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            libc::strlen(c"C".as_ptr()),
                        )
                        .to_vec();
                        __s.push(0);
                        (*it) = __s;
                    };
                } else if {
                    temporary!(__tmp_25: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_25,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_25,
                                6,
                                LvalueRef::bind(it)
                            )
                        ))),
                    )))
                } {
                    {
                        let __p = impl_;
                        if !__p.is_null() {
                            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_runtime_error =
                                Box::leak(Box::new(<std_runtime_error>::zero_init()));
                            std_runtime_error::constructor_2(
                                __p,
                                c"locale::facet::_S_create_c_locale name not valid".as_ptr(),
                            );
                            __p
                        },
                        "runtime_error",
                        [
                            ("St13runtime_error", |__p| Box::new(__p)),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_exception)
                            }),
                        ],
                    );
                }
            }
        }
        return impl_;
    }
    unsafe fn environment(
        __return: *mut Vec<libc::c_char>,
        mut variable: *const libc::c_char,
        other: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let other = other.as_ptr() as *const Vec<libc::c_char>;
        let mut value: *const libc::c_char = (libc::getenv(variable)).cast_const();
        __return.write(
            if (!((value).is_null())) && (((*value) as i32) != (('\0' as libc::c_char) as i32)) {
                std::slice::from_raw_parts(
                    value,
                    (0..).take_while(|&i| *(value).add(i) != 0).count() + 1,
                )
                .to_vec()
            } else {
                (*other).clone()
            },
        );
        return;
    }
}
impl Destructible for std___cpp2rust_locale_impl {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_locale_impl;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).facets).size()) {
                'for_body: {
                    std___cpp2rust_locale_impl::set(
                        LvalueRef::bind(this),
                        i,
                        std::ptr::null(),
                        0 as i32,
                        false,
                    );
                }
                i.prefix_inc();
            }
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
    }
}
impl std_locale {
    pub unsafe fn classic() -> LvalueRef<Const<std_locale>> {
        std::cell::LazyCell::force(&*&raw const classic_36);
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_36)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_30() -> LvalueRef<std_locale> {
    std::cell::LazyCell::force(&*&raw const global_37);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_37)),
    );
}
impl Destructible for std_locale {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_locale;
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
}
impl std_locale {
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_locale>>,
    ) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *mut std_locale;
        let other = other.as_ptr() as *const std_locale;
        {
            let __p = &mut (*(*other).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_add(__a));
        };
        if ({
            let __p = &mut (*(*this).impl__).references as *mut usize;
            let __a = 1_usize;
            ::libcc2rs::atomic_update_unsafe(__p, |__v: usize| __v.wrapping_sub(__a)).1
        }) == (0_usize)
        {
            {
                let __p = (*this).impl__;
                if !__p.is_null() {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        (*this).impl__ = (*other).impl__;
        return LvalueRef::bind(&(*this));
    }
}
impl std_locale {
    pub unsafe fn name(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_locale;
        std___cpp2rust_locale_impl::name(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            __return,
        );
        return;
    }
}
impl std_locale {
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_locale>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_locale;
        let other = other.as_ptr() as *const std_locale;
        return (((*this).impl__) == ((*other).impl__))
            || (((*(*this).impl__).is_named)
                && ((*(*other).impl__).is_named)
                && (Cpp17EqualityComparable::is_equal(
                    (&mut (*(*this).impl__).names).bind_lvalue_const(),
                    (&mut (*(*other).impl__).names).bind_lvalue_const(),
                )));
    }
}
impl std_locale {
    pub unsafe fn global(__return: *mut std_locale, loc: LvalueRef<Const<std_locale>>) {
        let loc = loc.as_ptr() as *const std_locale;
        let global: *mut std_locale = (__cpp2rust_global_locale_30()).as_ptr() as *mut std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(loc));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            object!(
                lock,
                std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                    (__cpp2rust_locale_lock_19()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_26,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_26,)
            )) != {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        } {
            {
                temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_27,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_27,)
                    ))
                    .as_ptr(),
                )
            };
        }
        _returned_old.release();
        return;
    }
}
impl std_locale {
    pub unsafe fn __find(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return std___cpp2rust_locale_impl::find(
            LvalueRef::bind(&raw const (*((*this).impl__).cast_const())),
            std_locale_id::__index(LvalueRef::bind(&raw const (*which))),
        );
    }
}
impl std_locale {
    pub unsafe fn __install(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut added: *const std_locale_facet,
    ) {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::set(
                LvalueRef::bind(__object),
                _index,
                added,
                _category,
                false,
            )
        };
    }
}
impl std_locale {
    pub unsafe fn __add(
        this: LvalueRef<Const<Self>>,
        which: LvalueRef<Const<std_locale_id>>,
        mut made: *const std_locale_facet,
    ) -> *const std_locale_facet {
        let this = this.as_ptr() as *const std_locale;
        let which = which.as_ptr() as *const std_locale_id;
        return {
            let __object = &raw mut (*(*this).impl__);
            let _index: usize = std_locale_id::__index(LvalueRef::bind(&raw const (*which)));
            let _category: i32 =
                std_locale_id::__get_category(LvalueRef::bind(&raw const (*which)));
            std___cpp2rust_locale_impl::add(LvalueRef::bind(__object), _index, made, _category)
        };
    }
}
impl std_locale {
    pub unsafe fn __name_of(
        this: LvalueRef<Const<Self>>,
        mut category: i32,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_locale;
        let mut index: i32 = 0;
        'loop_: while ((category) >> (index)) != (1) {
            index.prefix_inc();
        }
        return LvalueRef::bind(&(*((*(*this).impl__).names).element(index as usize)));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_ctype_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_ctype_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_ctype_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 1 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_31(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_ctype_char_ = Box::leak(Box::new(<std_ctype_char_>::zero_init()));
                std_ctype_char_::constructor_1(__p, std::ptr::null(), false, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_ctype_byname_char_ =
                    Box::leak(Box::new(<std_ctype_byname_char_>::zero_init()));
                std_ctype_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_ctype_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_numpunct_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_numpunct_char__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_numpunct_char_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 2 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_31(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_numpunct_char_ =
                    Box::leak(Box::new(<std_numpunct_char_>::zero_init()));
                std_numpunct_char_::constructor_1(__p, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_numpunct_byname_char_ =
                    Box::leak(Box::new(<std_numpunct_byname_char_>::zero_init()));
                std_numpunct_byname_char_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_numpunct_char_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  = Box::leak(Box::new(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ >::zero_init())); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
pub unsafe fn __cpp2rust_find_facet_38(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_39))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_ctype_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_39))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_ctype_char_>()) as *const std_ctype_char_
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_40(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_41))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_41))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(
                __p,
                ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >(),
            )
                as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_42(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_43))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_numpunct_char__::make(LvalueRef::bind(loc),),
            __base
        ) as *const std_locale_facet;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_43))),
            found,
        );
    }
    return {
        let __p = found;
        if __p.is_null() {
            std::ptr::null()
        } else {
            let __p = __p as *mut std_locale_facet;
            let __f = (*__p).__vptr.get().__cast;
            __f(__p, ::std::any::TypeId::of::<std_numpunct_char_>()) as *const std_numpunct_char_
        }
    };
}
pub unsafe fn use_facet_44(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_38(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_45(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_40(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
pub unsafe fn use_facet_46(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_42(LvalueRef::bind(loc));
    if (found).is_null() {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_bad_cast = Box::leak(Box::new(<std_bad_cast>::zero_init()));
                std_bad_cast::constructor_1(__p);
                __p
            },
            "bad_cast",
            [
                ("St8bad_cast", |__p| Box::new(__p)),
                ("St9exception", |__p| {
                    Box::new(base_ptr!(__p, __base) as *mut std_exception)
                }),
            ],
        );
    }
    return LvalueRef::bind(&(*found));
}
static mut locked_20: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_29: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_33: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
            c"LC_PAPER".as_ptr(),
            c"LC_NAME".as_ptr(),
            c"LC_ADDRESS".as_ptr(),
            c"LC_TELEPHONE".as_ptr(),
            c"LC_MEASUREMENT".as_ptr(),
            c"LC_IDENTIFICATION".as_ptr(),
        ]
    });
static mut order_34: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_35: std::cell::LazyCell<[*const libc::c_char; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"LC_CTYPE".as_ptr(),
            c"LC_NUMERIC".as_ptr(),
            c"LC_COLLATE".as_ptr(),
            c"LC_TIME".as_ptr(),
            c"LC_MONETARY".as_ptr(),
            c"LC_MESSAGES".as_ptr(),
        ]
    });
static mut classic_36: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_36),
            ))
        });
        __static
    }
});
static mut global_37: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_2(
                &raw mut *__v,
                LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_37),
            ))
        });
        __static
    }
});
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
            LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_47()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_28: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_28 = make_error_code_48(e,)))
        });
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
            LvalueRef::bind((system_category_49()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_49()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_50(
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
            temporary!(__tmp_29: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_29 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_50(LvalueRef::bind(&mut __tmp_29), LvalueRef::bind(condition))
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
            let mut __tmp_30 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_30,
                (0..).take_while(|&i| *(__tmp_30).add(i) != 0).count() + 1,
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
            let mut __tmp_31 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_31,
                (0..).take_while(|&i| *(__tmp_31).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_47()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_47() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_51);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_51)).__base);
}
pub unsafe fn system_category_49() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_52);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_52)).__base);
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
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_32,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_32,)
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
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_33 = {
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
                                __tmp_34,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_34,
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
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_35 = std::slice::from_raw_parts(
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
            temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_36 = std::slice::from_raw_parts(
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
static mut category_51: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_51),
                ))
            });
            __static
        }
    });
static mut category_52: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_52),
                ))
            });
            __static
        }
    });
pub type std__Ios_Fmtflags = i32;
pub const std__Ios_Fmtflags__S_boolalpha: std__Ios_Fmtflags = 1;
pub const std__Ios_Fmtflags__S_dec: std__Ios_Fmtflags = 2;
pub const std__Ios_Fmtflags__S_fixed: std__Ios_Fmtflags = 4;
pub const std__Ios_Fmtflags__S_hex: std__Ios_Fmtflags = 8;
pub const std__Ios_Fmtflags__S_internal: std__Ios_Fmtflags = 16;
pub const std__Ios_Fmtflags__S_left: std__Ios_Fmtflags = 32;
pub const std__Ios_Fmtflags__S_oct: std__Ios_Fmtflags = 64;
pub const std__Ios_Fmtflags__S_right: std__Ios_Fmtflags = 128;
pub const std__Ios_Fmtflags__S_scientific: std__Ios_Fmtflags = 256;
pub const std__Ios_Fmtflags__S_showbase: std__Ios_Fmtflags = 512;
pub const std__Ios_Fmtflags__S_showpoint: std__Ios_Fmtflags = 1024;
pub const std__Ios_Fmtflags__S_showpos: std__Ios_Fmtflags = 2048;
pub const std__Ios_Fmtflags__S_skipws: std__Ios_Fmtflags = 4096;
pub const std__Ios_Fmtflags__S_unitbuf: std__Ios_Fmtflags = 8192;
pub const std__Ios_Fmtflags__S_uppercase: std__Ios_Fmtflags = 16384;
pub unsafe fn operator_bitand_53(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_54(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_55(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_56(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_54(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_38, __tmp_37) => {
                __tmp_37.write(__tmp_38);
                __tmp_37
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_57(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_53(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_40, __tmp_39) => {
                __tmp_39.write(__tmp_40);
                __tmp_39
            }
        },
    );
}
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub unsafe fn operator_bitor_58(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) | (b as i32)) as std__Ios_Openmode;
}
pub type std__Ios_Iostate = i32;
pub const std__Ios_Iostate__S_goodbit: std__Ios_Iostate = 0;
pub const std__Ios_Iostate__S_badbit: std__Ios_Iostate = 1;
pub const std__Ios_Iostate__S_eofbit: std__Ios_Iostate = 2;
pub const std__Ios_Iostate__S_failbit: std__Ios_Iostate = 4;
pub unsafe fn operator_bitand_59(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_60(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_61(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_60(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_42, __tmp_41) => {
                __tmp_41.write(__tmp_42);
                __tmp_41
            }
        },
    );
}
pub type std__Ios_Seekdir = i32;
pub const std__Ios_Seekdir__S_beg: std__Ios_Seekdir = 0;
pub const std__Ios_Seekdir__S_cur: std__Ios_Seekdir = 1;
pub const std__Ios_Seekdir__S_end: std__Ios_Seekdir = 2;
pub type std_io_errc = i32;
pub const std_io_errc_stream: std_io_errc = 1;
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_iostream_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_iostream_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_iostream_category>(
            c"St28__cpp2rust_iostream_category",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_iostream_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_iostream_category, __base)
                as *mut std___cpp2rust_iostream_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_iostream_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_iostream_category,
                __base
            )
                as *const std___cpp2rust_iostream_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_iostream_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_iostream_category,
                    __base
                ) as *const std___cpp2rust_iostream_category),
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
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_iostream_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_iostream_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_iostream_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_iostream_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_iostream_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_iostream_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_iostream_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        return c"iostream".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_iostream_category;
        __return.write({
            let mut __tmp_43 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_43,
                (0..).take_while(|&i| *(__tmp_43).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_iostream_category::__VTABLE_0));
    }
}
pub unsafe fn iostream_category_62() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_63);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_63)).__base);
}
pub unsafe fn make_error_code_48(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_62()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_stream_word {
    pub index: i32,
    pub number: i64,
    pub pointer: *mut ::libc::c_void,
    pub next: *mut std___cpp2rust_stream_word,
}
pub static mut boolalpha_64: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_65: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_66: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_67: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_68: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_69: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_70: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_71: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_72: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_73: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_74: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_75: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_76: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_77: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_78: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_79: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_54(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_54(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_80: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_54(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_54(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_81: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_54(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_82: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_83: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_84: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_85: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_86: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_87: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_88: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_89: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_90: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_91: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_92: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_93: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_94: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_95: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_end });
pub type std_ios_base_event = u32;
pub const std_ios_base_event_erase_event: std_ios_base_event = 0;
pub const std_ios_base_event_imbue_event: std_ios_base_event = 1;
pub const std_ios_base_event_copyfmt_event: std_ios_base_event = 2;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_ios_base_failure {
    pub __base: std_system_error,
}
impl std_ios_base_failure {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_ios_base_failure>(c"NSt8ios_base7failureE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ios_base_failure>() {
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
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ios_base_failure, __base.__base.__base)
                as *mut std_ios_base_failure;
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
impl std_ios_base_failure {
    unsafe fn delete_virtual(__p: *mut std_ios_base_failure) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base_failure {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base_failure>) {
        let __p = this.as_ptr() as *mut std_ios_base_failure;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base_failure {
    pub unsafe fn constructor_1(
        this: *mut Self,
        message: LvalueRef<Const<Vec<libc::c_char>>>,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let message = message.as_ptr() as *const Vec<libc::c_char>;
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_2(&raw mut (*this).__base, *code, LvalueRef::bind(message));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut message: *const libc::c_char,
        code: LvalueRef<Const<std_error_code>>,
    ) {
        let code = code.as_ptr() as *const std_error_code;
        std_system_error::constructor_3(&raw mut (*this).__base, *code, message);
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.as_ptr() as *const std_ios_base_failure;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_ptr() as *mut std_ios_base_failure;
        std_system_error::constructor_9(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_ios_base_Init {
    __empty: EmptyObject,
}
impl std_ios_base_Init {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Destructible for std_ios_base_Init {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base_Init;
    }
}
impl Default for std_ios_base_Init {
    fn default() -> Self {
        unsafe {
            std_ios_base_Init {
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
pub struct std_ios_base___callback {
    pub function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
    pub index: i32,
    pub next: *mut std_ios_base___callback,
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ios_base {
    pub __vptr: VPtr<std_ios_base_VTable>,
    flags_: std__Ios_Fmtflags,
    precision_: isize,
    width_: isize,
    state_: std__Ios_Iostate,
    exceptions_: std__Ios_Iostate,
    callbacks_: *mut std_ios_base___callback,
    words_: *mut std___cpp2rust_stream_word,
    locale_: std_locale,
}
pub struct std_ios_base_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ios_base, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_ios_base),
    pub __destroy: unsafe fn(*mut std_ios_base),
}
impl std_ios_base {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_ios_base>(c"St8ios_base"),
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
    };
}
impl std_ios_base {
    unsafe fn delete_virtual(__p: *mut std_ios_base) {
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ios_base {
    unsafe fn destroy_virtual(this: LvalueRef<std_ios_base>) {
        let __p = this.as_ptr() as *mut std_ios_base;
        let __p = __p as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ios_base {
    pub unsafe fn flags_4(this: LvalueRef<Const<Self>>) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).flags_;
    }
    pub unsafe fn flags_5(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = flags;
        return old;
    }
    pub unsafe fn setf_6(this: LvalueRef<Self>, mut flags: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitor_assign_56(LvalueRef::bind(_a), flags)
        };
        return old;
    }
    pub unsafe fn setf_7(
        this: LvalueRef<Self>,
        mut flags: std__Ios_Fmtflags,
        mut mask: std__Ios_Fmtflags,
    ) -> std__Ios_Fmtflags {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: std__Ios_Fmtflags = (*this).flags_;
        (*this).flags_ = {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = (*this).flags_;
                operator_bitand_53(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_55(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_53(_a, mask)
            };
            operator_bitor_54(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_57(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_55(_a)
            })
        };
    }
    pub unsafe fn precision_9(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).precision_;
    }
    pub unsafe fn precision_10(this: LvalueRef<Self>, mut precision: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).precision_;
        (*this).precision_ = precision;
        return old;
    }
    pub unsafe fn width_11(this: LvalueRef<Const<Self>>) -> isize {
        let this = this.as_ptr() as *const std_ios_base;
        return (*this).width_;
    }
    pub unsafe fn width_12(this: LvalueRef<Self>, mut width: isize) -> isize {
        let this = this.as_ptr() as *mut std_ios_base;
        let mut old: isize = (*this).width_;
        (*this).width_ = width;
        return old;
    }
    pub unsafe fn sync_with_stdio(mut sync: bool) -> bool {
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_96);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_96)) = sync;
        return old;
    }
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: LvalueRef<Const<std_locale>>,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        let loc = loc.as_ptr() as *const std_locale;
        let old: *mut std_locale = __return as *mut std_locale;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_locale::copy_assign(
            LvalueRef::bind(&raw mut (*this).locale_),
            LvalueRef::bind(loc),
        );
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_imbue_event);
        _returned_old.release();
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_ios_base;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        return;
    }
    pub unsafe fn _M_getloc(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_locale>> {
        let this = this.as_ptr() as *const std_ios_base;
        return LvalueRef::bind(&(*this).locale_);
    }
    pub unsafe fn xalloc() -> i32 {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_97)).postfix_inc();
    }
    pub unsafe fn iword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<i64> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).number);
    }
    pub unsafe fn pword(this: LvalueRef<Self>, mut index: i32) -> LvalueRef<*mut ::libc::c_void> {
        let this = this.as_ptr() as *mut std_ios_base;
        let word: *mut std___cpp2rust_stream_word =
            (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                as *mut std___cpp2rust_stream_word;
        std_ios_base::__check_word(LvalueRef::bind(this), index);
        return LvalueRef::bind(&mut (*word).pointer);
    }
    pub unsafe fn register_callback(
        this: LvalueRef<Self>,
        mut function: Option<unsafe fn(std_ios_base_event, LvalueRef<std_ios_base>, i32)>,
        mut index: i32,
    ) {
        let this = this.as_ptr() as *mut std_ios_base;
        (*this).callbacks_ = Box::leak(Box::new(std_ios_base___callback {
            function: function,
            index: index,
            next: (*this).callbacks_,
        })) as *mut std_ios_base___callback;
    }
    unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        (&raw mut (*this).flags_).write({
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_54(_a, 2 as std__Ios_Fmtflags)
        });
        (&raw mut (*this).precision_).write(6_isize);
        (&raw mut (*this).width_).write(0_isize);
        (&raw mut (*this).state_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).exceptions_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).callbacks_).write(std::ptr::null_mut());
        (&raw mut (*this).words_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    unsafe fn __notify(this: LvalueRef<Self>, mut event: std_ios_base_event) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std_ios_base___callback = (*this).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    {
                        let _arg2: i32 = (*it).index;
                        ((*it).function).unwrap()(event, LvalueRef::bind(&mut (*this)), _arg2)
                    };
                }
                it = (*it).next;
            }
        }
    }
    unsafe fn __forget(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base;
        'loop_: while !(((*this).callbacks_).is_null()) {
            let mut next: *mut std_ios_base___callback = (*(*this).callbacks_).next;
            {
                let __p = (*this).callbacks_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).callbacks_ = next;
        }
        'loop_: while !(((*this).words_).is_null()) {
            let mut next: *mut std___cpp2rust_stream_word = (*(*this).words_).next;
            {
                let __p = (*this).words_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            (*this).words_ = next;
        }
    }
    unsafe fn __check_word(this: LvalueRef<Self>, mut index: i32) {
        let this = this.as_ptr() as *mut std_ios_base;
        if ((index) < (0)) || ((index) == (2147483647)) {
            let word: *mut std___cpp2rust_stream_word =
                (std_ios_base::__word(LvalueRef::bind(this), index)).as_ptr()
                    as *mut std___cpp2rust_stream_word;
            (*word).number = 0_i64;
            (*word).pointer = std::ptr::null_mut();
            {
                let _a: *mut std__Ios_Iostate = &mut (*this).state_;
                operator_bitor_assign_61(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_59(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_44: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_44,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_44,
                                        std_io_errc_stream
                                    )
                                )),
                            );
                            __p
                        },
                        "failure",
                        [
                            ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
    }
    unsafe fn __word(
        this: LvalueRef<Self>,
        mut index: i32,
    ) -> LvalueRef<std___cpp2rust_stream_word> {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let mut it: *mut std___cpp2rust_stream_word = (*this).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    if ((*it).index) == (index) {
                        return LvalueRef::bind(&mut (*it));
                    }
                }
                it = (*it).next;
            }
        }
        (*this).words_ = Box::leak(Box::new(std___cpp2rust_stream_word {
            index: index,
            number: 0_i64,
            pointer: std::ptr::null_mut(),
            next: (*this).words_,
        })) as *mut std___cpp2rust_stream_word;
        return LvalueRef::bind(&mut (*(*this).words_));
    }
    unsafe fn __copy_format(this: LvalueRef<Self>, other: LvalueRef<Const<std_ios_base>>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *const std_ios_base;
        std_ios_base::__forget(LvalueRef::bind(this));
        let mut last: *mut *mut std_ios_base___callback =
            &mut (*this).callbacks_ as *mut *mut std_ios_base___callback;
        {
            let mut it: *mut std_ios_base___callback = (*other).callbacks_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    (*last) = Box::leak(Box::new(std_ios_base___callback {
                        function: ((*it).function),
                        index: (*it).index,
                        next: std::ptr::null_mut(),
                    })) as *mut std_ios_base___callback;
                    last = &mut (*(*last)).next as *mut *mut std_ios_base___callback;
                }
                it = (*it).next;
            }
        }
        {
            let mut it: *mut std___cpp2rust_stream_word = (*other).words_;
            'loop_: while !((it).is_null()) {
                'for_body: {
                    let word: *mut std___cpp2rust_stream_word =
                        (std_ios_base::__word(LvalueRef::bind(this), (*it).index)).as_ptr()
                            as *mut std___cpp2rust_stream_word;
                    (*word).number = (*it).number;
                    (*word).pointer = (*it).pointer;
                }
                it = (*it).next;
            }
        }
        (*this).flags_ = (*other).flags_;
        (*this).precision_ = (*other).precision_;
        (*this).width_ = (*other).width_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
    }
    unsafe fn __swap_format(this: LvalueRef<Self>, other: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *mut std_ios_base;
        let other = other.as_ptr() as *mut std_ios_base;
        swap(
            (&mut (*this).flags_).bind_lvalue(),
            (&mut (*other).flags_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).precision_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).width_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
        swap(
            (&mut (*this).state_).bind_lvalue(),
            (&mut (*other).state_).bind_lvalue(),
        );
        swap(
            (&mut (*this).exceptions_).bind_lvalue(),
            (&mut (*other).exceptions_).bind_lvalue(),
        );
        swap(
            (&mut (*this).callbacks_).bind_lvalue(),
            (&mut (*other).callbacks_).bind_lvalue(),
        );
        swap(
            (&mut (*this).words_).bind_lvalue(),
            (&mut (*other).words_).bind_lvalue(),
        );
        swap(
            (&mut (*this).locale_).bind_lvalue(),
            (&mut (*other).locale_).bind_lvalue(),
        );
    }
}
impl Destructible for std_ios_base {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ios_base;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ios_base::__VTABLE_0));
        std_ios_base::__notify(LvalueRef::bind(this), std_ios_base_event_erase_event);
        std_ios_base::__forget(LvalueRef::bind(this));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut category_63: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_63),
                ))
            });
            __static
        }
    });
static mut synced_96: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_97: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_basic_streambuf_char__std_char_traits_char__ {
    pub __vptr: VPtr<std_basic_streambuf_char__std_char_traits_char___VTable>,
    eback_: *mut libc::c_char,
    gptr_: *mut libc::c_char,
    egptr_: *mut libc::c_char,
    pbase_: *mut libc::c_char,
    pptr_: *mut libc::c_char,
    epptr_: *mut libc::c_char,
    locale_: std_locale,
}
pub struct std_basic_streambuf_char__std_char_traits_char___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_basic_streambuf_char__std_char_traits_char__,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub __destroy: unsafe fn(*mut std_basic_streambuf_char__std_char_traits_char__),
    pub imbue: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__,
    pub seekoff: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub showmanyc: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> isize,
    pub xsgetn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *mut libc::c_char,
        isize,
    ) -> isize,
    pub underflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub uflow: unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) -> i32,
    pub pbackfail:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
    pub xsputn: unsafe fn(
        LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        *const libc::c_char,
        isize,
    ) -> isize,
    pub overflow:
        unsafe fn(LvalueRef<std_basic_streambuf_char__std_char_traits_char__>, i32) -> i32,
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_char__std_char_traits_char__>(
                c"St15basic_streambufIcSt11char_traitsIcEE",
            ),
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
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsgetn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::underflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::pbackfail(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::xsputn(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::overflow(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
        };
    pub unsafe fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .imbue;
        __f(this, __a0)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .setbuf;
        __f(this, __a0, __a1)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .seekpos;
        __f(this, __a0, __a1)
    }
    pub unsafe fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .sync;
        __f(this)
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .showmanyc;
        __f(this)
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsgetn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .underflow;
        __f(this)
    }
    pub unsafe fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .uflow;
        __f(this)
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .pbackfail;
        __f(this, __a0)
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .xsputn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__))
            .__vptr
            .get()
            .overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_streambuf_char__std_char_traits_char__) {
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_streambuf_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __p = __p as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_char__std_char_traits_char__ {
    pub unsafe fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: i32 = char_traits_to_int_type_98(LvalueRef::bind(&(*(*this).gptr_))) as i32;
            (*this).gptr_.prefix_inc();
            return c;
        }
        return std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(
            this,
        ));
    }
    pub unsafe fn sgetc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if ((*this).gptr_) != ((*this).egptr_) {
            char_traits_to_int_type_98(LvalueRef::bind(&(*(*this).gptr_))) as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
                this,
            ))
        };
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_98(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_98(LvalueRef::bind(&c)) as i32,
        );
    }
    pub unsafe fn sputn(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write(std::ptr::null_mut());
        (&raw mut (*this).gptr_).write(std::ptr::null_mut());
        (&raw mut (*this).egptr_).write(std::ptr::null_mut());
        (&raw mut (*this).pbase_).write(std::ptr::null_mut());
        (&raw mut (*this).pptr_).write(std::ptr::null_mut());
        (&raw mut (*this).epptr_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write((*other).eback_);
        (&raw mut (*this).gptr_).write((*other).gptr_);
        (&raw mut (*this).egptr_).write((*other).egptr_);
        (&raw mut (*this).pbase_).write((*other).pbase_);
        (&raw mut (*this).pptr_).write((*other).pptr_);
        (&raw mut (*this).epptr_).write((*other).epptr_);
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*other).locale_));
    }
    unsafe fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let _a0 = _a0.as_ptr() as *const std_locale;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: *mut libc::c_char,
        mut _a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return this;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut _a0: std_fpos___mbstate_t_,
        mut _a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return 0_isize;
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut read: isize = 0_isize;
        'loop_: while (read) < (n) {
            let mut available: isize = (((*this).egptr_ as usize)
                .wrapping_sub((*this).gptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (read)) {
                    available
                } else {
                    (n) - (read)
                };
                char_traits_copy_99(
                    chars.offset((read) as isize),
                    ((*this).gptr_).cast_const(),
                    count as usize,
                );
                (*this).gptr_ = ((*this).gptr_).wrapping_add(count as usize);
                read += count;
                continue 'loop_;
            }
            let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(
                LvalueRef::bind(this),
            );
            if {
                temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_45 = char_traits_eof_100() as i32);
                    char_traits_eq_int_type_101(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_45))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_102(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_100() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_46 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_47 = char_traits_eof_100() as i32);
                char_traits_eq_int_type_101(
                    LvalueRef::bind(&mut __tmp_46),
                    LvalueRef::bind(&mut __tmp_47),
                )
            }
        } {
            return char_traits_eof_100() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_98(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_100() as i32;
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let mut written: isize = 0_isize;
        'loop_: while (written) < (n) {
            let mut available: isize = (((*this).epptr_ as usize)
                .wrapping_sub((*this).pptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (written)) {
                    available
                } else {
                    (n) - (written)
                };
                char_traits_copy_99(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_48 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_98(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_49 = char_traits_eof_100() as i32);
                    char_traits_eq_int_type_101(
                        LvalueRef::bind(&mut __tmp_48),
                        LvalueRef::bind(&mut __tmp_49),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_100() as i32;
    }
}
impl Destructible for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_char__std_char_traits_char__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_char__std_char_traits_char__>>,
    ) -> LvalueRef<std_basic_streambuf_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = (*other).eback_;
        (*this).gptr_ = (*other).gptr_;
        (*this).egptr_ = (*other).egptr_;
        (*this).pbase_ = (*other).pbase_;
        (*this).pptr_ = (*other).pptr_;
        (*this).epptr_ = (*other).epptr_;
        {
            let _other: *const std_locale = &(*other).locale_;
            std_locale::copy_assign(
                LvalueRef::bind(&raw mut (*this).locale_),
                LvalueRef::bind(_other),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).buffer_).write(std_basic_ios_char__std_char_traits_char__::rdbuf_16(
            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
        ));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: libc::c_char,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        if (!((*this).failed_))
            && ((std_basic_streambuf_char__std_char_traits_char__::sputc(
                LvalueRef::bind(&raw mut (*(*this).buffer_)),
                value,
            )) == (-1_i32 as i32))
        {
            (*this).failed_ = true;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_ostreambuf_iterator_char__std_char_traits_char__;
        return (*this).failed_;
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub static mut upper_103: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_104: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_105: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_106: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_107: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_108: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_109: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_110: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_111: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_112: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_113: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_114: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ctype_base {
    __empty: EmptyObject,
}
impl std_ctype_base {
    pub unsafe fn __classic_mask(mut c: i32) -> u16 {
        if ((c) >= (('a' as libc::c_char) as i32)) && ((c) <= (('z' as libc::c_char) as i32)) {
            return (((((512 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('f' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('A' as libc::c_char) as i32)) && ((c) <= (('Z' as libc::c_char) as i32)) {
            return (((((256 as u16) as i32) | ((1024 as u16) as i32)) | ((16384 as u16) as i32))
                | (if (c) <= (('F' as libc::c_char) as i32) {
                    (4096 as u16) as i32
                } else {
                    0
                })) as u16;
        }
        if ((c) >= (('0' as libc::c_char) as i32)) && ((c) <= (('9' as libc::c_char) as i32)) {
            return ((((2048 as u16) as i32) | ((4096 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == ((' ' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((16384 as u16) as i32))
                as u16;
        }
        if (c) == (('\t' as libc::c_char) as i32) {
            return ((((8192 as u16) as i32) | ((1 as u16) as i32)) | ((2 as u16) as i32)) as u16;
        }
        if ((c) >= (('\n' as libc::c_char) as i32)) && ((c) <= (('\r' as libc::c_char) as i32)) {
            return (((8192 as u16) as i32) | ((2 as u16) as i32)) as u16;
        }
        if (((c) >= (0)) && ((c) < ((' ' as libc::c_char) as i32))) || ((c) == (127)) {
            return 2 as u16;
        }
        return if ((c) > ((' ' as libc::c_char) as i32)) && ((c) < (127)) {
            (((4 as u16) as i32) | ((16384 as u16) as i32)) as u16
        } else {
            0_u16
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_ctype_table {
    pub masks: [u16; 256],
}
impl std___cpp2rust_ctype_table {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).masks).write([0_u16; 256]);
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    (*this).masks[(c) as usize] = std_ctype_base::__classic_mask(c);
                }
                c.prefix_inc();
            }
        }
    }
    pub unsafe fn use_c_library(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___cpp2rust_ctype_table;
        {
            let mut c: i32 = 0;
            'loop_: while (c) < (256) {
                'for_body: {
                    let mut mask: i32 = 0;
                    mask |= if libcc2rs::ctype::isupper(c) != 0 {
                        (256 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::islower(c) != 0 {
                        (512 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isalpha(c) != 0 {
                        (1024 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isdigit(c) != 0 {
                        (2048 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isxdigit(c) != 0 {
                        (4096 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isspace(c) != 0 {
                        (8192 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isprint(c) != 0 {
                        (16384 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::iscntrl(c) != 0 {
                        (2 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::ispunct(c) != 0 {
                        (4 as u16) as i32
                    } else {
                        0
                    };
                    mask |= if libcc2rs::ctype::isblank(c) != 0 {
                        (1 as u16) as i32
                    } else {
                        0
                    };
                    (*this).masks[(c) as usize] = mask as u16;
                }
                c.prefix_inc();
            }
        }
    }
}
pub static mut table_size_115: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { 256_usize });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_char_ {
    pub __base_1: EmptyBase<std_ctype_base>,
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_ctype_char__VTable>,
    table_: *const u16,
    owned_: *const u16,
}
pub struct std_ctype_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ctype_char_, ::std::any::TypeId) -> *mut (),
    pub do_toupper_17: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_toupper_18: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_tolower_19: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_tolower_20: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *mut libc::c_char,
        *const libc::c_char,
    ) -> *const libc::c_char,
    pub do_widen_21: unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char) -> libc::c_char,
    pub do_widen_22: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
    pub do_narrow_23:
        unsafe fn(LvalueRef<Const<std_ctype_char_>>, libc::c_char, libc::c_char) -> libc::c_char,
    pub do_narrow_24: unsafe fn(
        LvalueRef<Const<std_ctype_char_>>,
        *const libc::c_char,
        *const libc::c_char,
        libc::c_char,
        *mut libc::c_char,
    ) -> *const libc::c_char,
}
impl std_ctype_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_char_, __base) as *mut std_ctype_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_char_>(c"St5ctypeIcE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_char_::do_toupper_17(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_char_::do_tolower_19(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_17_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_17;
        __f(this, __a0)
    }
    pub unsafe fn do_toupper_18_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_toupper_18;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_tolower_19_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_19;
        __f(this, __a0)
    }
    pub unsafe fn do_tolower_20_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *mut libc::c_char,
        __a1: *const libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_tolower_20;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_widen_21_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_21;
        __f(this, __a0)
    }
    pub unsafe fn do_widen_22_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_widen_22;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_narrow_23_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: libc::c_char,
        __a1: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_23;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_narrow_24_virtual(
        this: LvalueRef<Const<std_ctype_char_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: libc::c_char,
        __a3: *mut libc::c_char,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_char_))
            .__vptr
            .get()
            .do_narrow_24;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut table: *const u16,
        mut del: bool,
        mut references: usize,
    ) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        (&raw mut (*this).table_).write(if !((table).is_null()) {
            table
        } else {
            std_ctype_char_::classic_table()
        });
        (&raw mut (*this).owned_).write(if (!((table).is_null())) && (del) {
            table
        } else {
            std::ptr::null()
        });
    }
    pub unsafe fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (((*(*this).table_.offset((c as u8) as isize)) as i32) & (kinds as i32)) != (0);
    }
    pub unsafe fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut kinds: *mut u16,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*kinds) = *(*this).table_.offset(((*begin) as u8) as isize);
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    pub unsafe fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (!(std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin)))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin) != (end))
            && (std_ctype_char_::is_2(LvalueRef::bind(this), kinds, *begin))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    pub unsafe fn toupper_6(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_toupper_18_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn tolower_8(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_tolower_20_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn widen_10(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_widen_22_virtual(LvalueRef::bind(this), begin, end, to);
    }
    pub unsafe fn narrow_12(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut other: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), c, other);
    }
    pub unsafe fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return std_ctype_char_::do_narrow_24_virtual(LvalueRef::bind(this), begin, end, other, to);
    }
    pub unsafe fn table(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this = this.as_ptr() as *const std_ctype_char_;
        return (*this).table_;
    }
    pub unsafe fn classic_table() -> *const u16 {
        std::cell::LazyCell::force(&*&raw const table_116);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_116))
            .masks
            .as_ptr();
    }
    unsafe fn do_toupper_17(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            (((c as i32) - (('a' as libc::c_char) as i32)) + (('A' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_toupper_18(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_toupper_17_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_tolower_19(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return if ((c as i32) >= (('A' as libc::c_char) as i32))
            && ((c as i32) <= (('Z' as libc::c_char) as i32))
        {
            (((c as i32) - (('A' as libc::c_char) as i32)) + (('a' as libc::c_char) as i32))
                as libc::c_char
        } else {
            c
        };
    }
    unsafe fn do_tolower_20(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut libc::c_char,
        mut end: *const libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_char_::do_tolower_19_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_widen_21(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_widen_22(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_widen_21_virtual(LvalueRef::bind(this), *begin);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_narrow_23(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut _a1: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        return c;
    }
    unsafe fn do_narrow_24(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_char_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_char_::do_narrow_23_virtual(LvalueRef::bind(this), *begin, other);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn __use_table(this: LvalueRef<Self>, mut table: *const u16) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (*this).table_ = table;
    }
}
impl Destructible for std_ctype_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_char_::__VTABLE_1));
        if !(((*this).owned_).is_null()) {
            {
                let __p = (*this).owned_;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    ) as *const [u16]
                        as *mut [u16]))
                }
            };
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut id_39: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (1 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_byname_char_ {
    pub __base: std_ctype_char_,
    name_: Vec<libc::c_char>,
    is_classic_: bool,
    masks_: std___cpp2rust_ctype_table,
}
impl std_ctype_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_char_>() {
                return (base_ptr!(__p, __base) as *mut std_ctype_char_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base.__base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_char_, __base.__base)
                as *mut std_ctype_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_char__VTable = std_ctype_char__VTable {
        __type: TypeInfo::of::<std_ctype_byname_char_>(c"St12ctype_bynameIcE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_ctype_byname_char_, __base) as *mut std_ctype_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_toupper_17: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_toupper(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_toupper_18: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_toupper_18(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_tolower_19: |__this, __a0| unsafe {
            std_ctype_byname_char_::do_tolower(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_ctype_char_,
                    std_ctype_byname_char_,
                    __base
                ) as *const std_ctype_byname_char_),
                __a0,
            )
        },
        do_tolower_20: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_tolower_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_widen_21: |__this, __a0| unsafe {
            std_ctype_char_::do_widen_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
            )
        },
        do_widen_22: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_char_::do_widen_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_23: |__this, __a0, __a1| unsafe {
            std_ctype_char_::do_narrow_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
            )
        },
        do_narrow_24: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_char_::do_narrow_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_char_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_toupper_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_toupper_17_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
    pub unsafe fn do_tolower_virtual(
        this: LvalueRef<Const<std_ctype_byname_char_>>,
        __a0: libc::c_char,
    ) -> libc::c_char {
        std_ctype_char_::do_tolower_19_virtual(
            LvalueRef::bind(
                base_ptr!(this.as_ptr() as *const std_ctype_byname_char_, __base)
                    as *const std_ctype_char_,
            ),
            __a0,
        )
    }
}
impl std_ctype_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_byname_char_>) {
        let __p = this.as_ptr() as *mut std_ctype_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut name: *const libc::c_char,
        mut references: usize,
    ) {
        {
            temporary!(__tmp_50: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_50 = std::slice::from_raw_parts(
                        name,
                        (0..).take_while(|&i| *(name).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                references,
            )
        };
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_ctype_char_::constructor_1(
            &raw mut (*this).__base,
            std::ptr::null(),
            false,
            references,
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        (&raw mut (*this).name_).write((*name).clone());
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_31(LvalueRef::bind(name)));
        std___cpp2rust_ctype_table::constructor_1(&raw mut (*this).masks_);
        if !((*this).is_classic_) {
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
            );
            std___cpp2rust_ctype_table::use_c_library(LvalueRef::bind(&raw mut (*this).masks_));
            {
                let _table: *const u16 = ((*this).masks_.masks.as_mut_ptr()).cast_const();
                std_ctype_char_::__use_table(LvalueRef::bind(&raw mut (*this).__base), _table)
            };
        }
    }
    unsafe fn do_toupper(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_toupper_17(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return ({
            let mut __tmp_51 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_51)) {
                ((__tmp_51) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_51
            }
        }) as libc::c_char;
    }
    unsafe fn do_tolower(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_byname_char_;
        if (*this).is_classic_ {
            return std_ctype_char_::do_tolower_19(LvalueRef::bind(&raw const (*this).__base), c);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as libc::c_char;
    }
}
impl Destructible for std_ctype_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_widen_117(
    __return: *mut Vec<libc::c_char>,
    mut text: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = vec![0];
    let _dtor_result = DestroyGuard::new(&raw mut result);
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            {
                let mut __tmp_52 = { (*text) as libc::c_char };
                (result).pop();
                (result).push(__tmp_52);
                (result).push(0)
            };
        }
        text.prefix_inc();
    }
    __return.write(std::mem::replace(&mut result, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_from_locale_118(
    mut text: *const libc::c_char,
    result: LvalueRef<Vec<libc::c_char>>,
) {
    let result = result.as_ptr() as *mut Vec<libc::c_char>;
    {
        let mut __s = ::std::slice::from_raw_parts(text, libc::strlen(text)).to_vec();
        __s.push(0);
        (*result) = __s;
    };
}
pub unsafe fn __cpp2rust_character_119(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_118(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_120(
    __return: *mut Vec<libc::c_char>,
    mut grouping: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = std::slice::from_raw_parts(
        grouping,
        (0..).take_while(|&i| *(grouping).add(i) != 0).count() + 1,
    )
    .to_vec();
    let _dtor_result = DestroyGuard::new(&raw mut result);
    __return.write(
        if (!((result).len() <= 1))
            && (((result[0_usize] as i32) <= (0)) || ((result[0_usize] as i32) == (127)))
        {
            vec![0]
        } else {
            (result).clone()
        },
    );
    return;
}
pub static mut id_43: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_char_ {
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_numpunct_char__VTable>,
    point_: libc::c_char,
    separator_: libc::c_char,
    grouping_: Vec<libc::c_char>,
}
pub struct std_numpunct_char__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_numpunct_char_, ::std::any::TypeId) -> *mut (),
    pub do_decimal_point: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_thousands_sep: unsafe fn(LvalueRef<Const<std_numpunct_char_>>) -> libc::c_char,
    pub do_grouping: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_truename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
    pub do_falsename: unsafe fn(LvalueRef<Const<std_numpunct_char_>>, *mut Vec<libc::c_char>),
}
impl std_numpunct_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_char_, __base) as *mut std_numpunct_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_char_>(c"NSt7__cxx118numpunctIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
    pub unsafe fn do_decimal_point_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub unsafe fn do_thousands_sep_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub unsafe fn do_grouping_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_grouping;
        __f(this, __a0)
    }
    pub unsafe fn do_truename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_truename;
        __f(this, __a0)
    }
    pub unsafe fn do_falsename_virtual(
        this: LvalueRef<Const<std_numpunct_char_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_char_))
            .__vptr
            .get()
            .do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_char_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        (&raw mut (*this).point_).write('.' as libc::c_char);
        (&raw mut (*this).separator_).write(',' as libc::c_char);
        (&raw mut (*this).grouping_).write(vec![0]);
    }
    pub unsafe fn decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_decimal_point_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return std_numpunct_char_::do_thousands_sep_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_grouping_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_truename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        std_numpunct_char_::do_falsename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    unsafe fn do_decimal_point(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).point_;
    }
    unsafe fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_numpunct_char_;
        return (*this).separator_;
    }
    unsafe fn do_grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __return.write(((*this).grouping_).clone());
        return;
    }
    unsafe fn do_truename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_117(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_117(__return, c"false".as_ptr());
        return;
    }
}
impl Destructible for std_numpunct_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_char_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).grouping_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_byname_char_ {
    pub __base: std_numpunct_char_,
}
impl std_numpunct_byname_char_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_char_>() {
                return (base_ptr!(__p, __base) as *mut std_numpunct_char_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base.__base)
                as *mut std_numpunct_byname_char_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_char__VTable = std_numpunct_char__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_char_>(c"NSt7__cxx1115numpunct_bynameIcEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_char_, __base)
                as *mut std_numpunct_byname_char_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_char_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_char_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_char_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_char_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_char_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_char_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_char_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_char_),
                __a0,
            )
        },
    };
}
impl std_numpunct_byname_char_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_byname_char_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_byname_char_>) {
        let __p = this.as_ptr() as *mut std_numpunct_byname_char_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_char_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_numpunct_char_::constructor_1(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !(__cpp2rust_is_classic_31(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_119(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_119(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_53,
                                __cpp2rust_grouping_120(
                                    &raw mut __tmp_53,
                                    (libc::nl_langinfo((65538_u32) as i32)).cast_const(),
                                )
                            ))),
                            vec![0],
                        );
                    }
                };
            }
        }
    }
}
impl Destructible for std_numpunct_byname_char_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_byname_char_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_group_121(
    __return: *mut Vec<libc::c_char>,
    digits: LvalueRef<Const<Vec<libc::c_char>>>,
    mut separator: libc::c_char,
    grouping: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let digits = digits.as_ptr() as *const Vec<libc::c_char>;
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    if (*grouping).len() <= 1 {
        __return.write((*digits).clone());
        return;
    }
    let mut reversed: Vec<libc::c_char> = vec![0];
    let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize = (*digits).len() - 1;
        'loop_: while (i) > (0_usize) {
            'for_body: {
                let mut size: libc::c_char = (&(*grouping))[group];
                if ((size as i32) > (0)) && ((size as i32) != (127)) && ((count) == (size as i32)) {
                    {
                        (reversed).pop();
                        (reversed).push(separator);
                        (reversed).push(0)
                    };
                    count = 0;
                    if ((group).wrapping_add(1_usize)) < ((*grouping).len() - 1) {
                        group.prefix_inc();
                    }
                }
                {
                    let mut __tmp_54 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_54);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_55: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_122 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_55 = CxxAllocator::zero_init());
            basic_string_construct_124(__return, _first, _last, LvalueRef::bind(&mut __tmp_55))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_put_125(
    mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
    stream: LvalueRef<std_ios_base>,
    mut fill: libc::c_char,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
    mut prefix: usize,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let stream = stream.as_ptr() as *mut std_ios_base;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    let mut width: isize = std_ios_base::width_11(LvalueRef::bind(&raw const (*stream)));
    let mut padding: usize = if (width) > (((*text).len() - 1) as isize) {
        (width as usize).wrapping_sub((*text).len() - 1)
    } else {
        0_usize
    };
    std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), 0_isize);
    let mut adjust: std__Ios_Fmtflags = {
        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        operator_bitand_53(_a, 176 as std__Ios_Fmtflags)
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        (*text).len() - 1
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) <= ((*text).len() - 1) {
            'for_body: {
                if (i) == (before) {
                    'loop_: while (padding) > (0_usize) {
                        'for_body: {
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                                LvalueRef::bind(&raw mut out),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if (i) < ((*text).len() - 1) {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , ( & ( * text ) ) [   i   ] , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(
                        LvalueRef::bind(&raw mut out),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub static mut id_41: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub __base: std_locale_facet,
    pub __vptr:
        VPtr<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable>,
}
pub struct std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub do_put_11: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_12: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_13: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_14: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_15: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_16: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_17: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
    pub do_put_18: unsafe fn(
        LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>>,
        std_ostreambuf_iterator_char__std_char_traits_char__,
        LvalueRef<std_ios_base>,
        libc::c_char,
        *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__,
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
        >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
                __base
            )
                as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable =
        std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____VTable {
            __type: TypeInfo::of::<
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
            >(c"St7num_putIcSt19ostreambuf_iteratorIcSt11char_traitsIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_13(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_15(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_17(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_18(LvalueRef::bind( __this.as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  ), __a0,__a1,__a2,__a3,)
            },
        };
    pub unsafe fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
        >,
        __a0: std_ostreambuf_iterator_char__std_char_traits_char__,
        __a1: LvalueRef<std_ios_base>,
        __a2: libc::c_char,
        __a3: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let __f = (*(this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___))
            .__vptr
            .get()
            .do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn delete_virtual(
        __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>,
    ) {
        let __p = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
    }
    pub unsafe fn put_2(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_11_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: bool,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        if (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_46(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        return {
            temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_56,
                    if value {
                        std_numpunct_char_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_56,
                        );
                    } else {
                        std_numpunct_char_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_56,
                        );
                    }
                );
                __cpp2rust_put_125(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_56),
                    0_usize,
                )
            }
        };
    }
    unsafe fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_float_24_long_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"L" .as_ptr() , ) ;
    }
    unsafe fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut flags: std__Ios_Fmtflags =
            std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = {
                    let _a: std__Ios_Fmtflags = flags;
                    operator_bitand_53(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_54(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_55(_a)
                    })
                };
                operator_bitor_54(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_54(_a, 512 as std__Ios_Fmtflags)
        });
        out =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(this),
                out,
                LvalueRef::bind(stream),
                fill,
                value as u64,
                c"".as_ptr(),
            );
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), flags);
        return out;
    }
    unsafe fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_ptr() as *mut std_ios_base;
        return (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, flag)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    unsafe fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, 74 as std__Ios_Fmtflags)
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__to_unsigned ( value , ) , c"" .as_ptr() , ) ;
        }
        let mut magnitude: u64 = value as u64;
        if (value) < (0_i64) {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , c"-" .as_ptr() , ) ;
        }
        return {
            let __object = this;
            let _stream: *mut std_ios_base = stream;
            let _sign: *const libc::c_char =
                if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                    LvalueRef::bind(stream),
                    2048 as std__Ios_Fmtflags,
                ) {
                    c"+".as_ptr()
                } else {
                    c"".as_ptr()
                };
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__put_integer(
                LvalueRef::bind(__object),
                out,
                LvalueRef::bind(_stream),
                fill,
                magnitude,
                _sign,
            )
        };
    }
    unsafe fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    unsafe fn __widen(
        __return: *mut Vec<libc::c_char>,
        kinds: LvalueRef<Const<std_ctype_char_>>,
        mut text: *const libc::c_char,
    ) {
        let kinds = kinds.as_ptr() as *const std_ctype_char_;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                {
                    let mut __tmp_57 =
                        { std_ctype_char_::widen_10(LvalueRef::bind(&raw const (*kinds)), *text) };
                    (result).pop();
                    (result).push(__tmp_57);
                    (result).push(0)
                };
            }
            text.prefix_inc();
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
        mut sign: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_44(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut radix: u32 = if (base as i32) == ((64 as std__Ios_Fmtflags) as i32) {
            8
        } else {
            if (base as i32) == ((8 as std__Ios_Fmtflags) as i32) {
                16
            } else {
                10
            }
        } as u32;
        object!(prefix, Vec<libc::c_char>, |prefix| {
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen(
                prefix,
                LvalueRef::bind(kinds),
                sign,
            )
        });
        let mut has_base: bool = ((value) != (0_u64))
            && (std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                512 as std__Ios_Fmtflags,
            ));
        if (has_base) && ((radix) == (16_u32)) {
            {
                temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    prefix = std::mem::replace( &mut ( * (temporary!(__tmp_58, std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( &raw mut __tmp_58 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) ) ) )  , vec![0]) ;
                }
            };
        }
        let mut reversed: Vec<libc::c_char> = vec![0];
        let _dtor_reversed = DestroyGuard::new(&raw mut reversed);
        let mut __do_while = true;
        'loop_: while __do_while || ((value) != (0_u64)) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            {
                let mut __tmp_59 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        if (digit) < (10_u32) {
                            (('0' as libc::c_char) as u32).wrapping_add(digit)
                        } else {
                            ((if upper {
                                'A' as libc::c_char
                            } else {
                                'a' as libc::c_char
                            }) as u32)
                                .wrapping_add((digit).wrapping_sub(10_u32))
                        } as libc::c_char,
                    )
                };
                (reversed).pop();
                (reversed).push(__tmp_59);
                (reversed).push(0)
            };
            value = (value).wrapping_div(radix as u64);
        }
        object!(digits, Vec<libc::c_char>, |digits| {
            temporary!(__tmp_60: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_122 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_60 = CxxAllocator::zero_init());
                basic_string_construct_124(digits, _first, _last, LvalueRef::bind(&mut __tmp_60))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_46(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        {
            temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                digits = std::mem::replace(
                    &mut (*(temporary!(__tmp_61, {
                        let _separator: libc::c_char =
                            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                        temporary!(
                            __tmp_62,
                            std_numpunct_char_::grouping(
                                LvalueRef::bind(&raw const (*marks)),
                                &raw mut __tmp_62,
                            )
                        );
                        __cpp2rust_group_121(
                            &raw mut __tmp_61,
                            LvalueRef::bind(&digits),
                            _separator,
                            LvalueRef::bind(&mut __tmp_62),
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                temporary!(__tmp_63: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut digits;
                        temporary!(
                            __tmp_63,
                            Constructor::construct(
                                &raw mut __tmp_63,
                                ((&mut (RandomAccessIterator::Vec((digits).as_mut_ptr())))
                                    .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_126(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_63),
                            std_ctype_char_::widen_10(
                                LvalueRef::bind(&raw const (*kinds)),
                                '0' as libc::c_char,
                            ),
                        )
                    };
                }
            };
        }
        return {
            temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_64 = {
                        let mut __s = (prefix).clone();
                        __s.append_chars((digits).chars());
                        __s
                    }
                );
                let _prefix: usize = (prefix).len() - 1;
                __cpp2rust_put_125(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_64),
                    _prefix,
                )
            }
        };
    }
    unsafe fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            )
        } else {
            libc::snprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            )
        };
        object!(
            text,
            CxxVector<libc::c_char>,
            |text| Constructor::construct(text, ((size as usize).wrapping_add(1_usize),))
        );
        if is_hex {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                value,
            );
        } else {
            libc::snprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                precision,
                value,
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_44(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_65 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_65);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_66 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_66);
                (result).push(0)
            };
            {
                let mut __tmp_67 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_67);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_46(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_68 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_68);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_69,
                        if is_hex {
                            (&raw mut __tmp_69).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_70,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_70,
                                    )
                                );
                                __cpp2rust_group_121(
                                    &raw mut __tmp_69,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_70),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_71 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_71);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_72 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_72);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_125(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
    unsafe fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_53(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
                LvalueRef::bind(stream),
                16384 as std__Ios_Fmtflags,
            );
        let mut is_hex: bool = (kind as i32) == ((260 as std__Ios_Fmtflags) as i32);
        let mut format: Vec<libc::c_char> = std::slice::from_raw_parts(
            c"%".as_ptr(),
            (0..).take_while(|&i| *(c"%".as_ptr()).add(i) != 0).count() + 1,
        )
        .to_vec();
        let _dtor_format = DestroyGuard::new(&raw mut format);
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__has(
            LvalueRef::bind(stream),
            1024 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['#' as libc::c_char]);
            };
        }
        if !(is_hex) {
            {
                let __s =
                    ::std::slice::from_raw_parts(c".*".as_ptr(), libc::strlen(c".*".as_ptr()))
                        .to_vec();
                (format).append_chars(&__s);
            };
        }
        {
            let __s = ::std::slice::from_raw_parts(length, libc::strlen(length)).to_vec();
            (format).append_chars(&__s);
        };
        {
            (format).append_chars(&[if is_hex {
                if upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }
            } else {
                if (kind as i32) == ((4 as std__Ios_Fmtflags) as i32) {
                    if upper {
                        'F' as libc::c_char
                    } else {
                        'f' as libc::c_char
                    }
                } else {
                    if (kind as i32) == ((256 as std__Ios_Fmtflags) as i32) {
                        if upper {
                            'E' as libc::c_char
                        } else {
                            'e' as libc::c_char
                        }
                    } else {
                        if upper {
                            'G' as libc::c_char
                        } else {
                            'g' as libc::c_char
                        }
                    }
                }
            }]);
        };
        let mut precision: i32 =
            std_ios_base::precision_9(LvalueRef::bind(&raw const (*stream))) as i32;
        let mut size: i32 = if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            )
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                std::ptr::null_mut() as *mut libc::c_char,
                0_usize as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            )
        };
        object!(
            text,
            CxxVector<libc::c_char>,
            |text| Constructor::construct(text, ((size as usize).wrapping_add(1_usize),))
        );
        if is_hex {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(value).into()].as_ptr(),
            );
        } else {
            libcc2rs::unsafe_va::vsnprintf(
                (text).data() as *mut libc::c_char,
                (text).size() as usize,
                (format).as_ptr() as *const libc::c_char,
                [(precision).into(), (value).into()].as_ptr(),
            );
        }
        let kinds: *const std_ctype_char_ = (use_facet_44(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            {
                let mut __tmp_73 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_73);
                (result).push(0)
            };
            next.prefix_inc();
        }
        if (is_hex)
            && (((end).wrapping_sub(next)) > (2_usize))
            && (((*(text).element(next)) as i32) == (('0' as libc::c_char) as i32))
            && ((((*(text).element((next).wrapping_add(1_usize))) as i32)
                == (('x' as libc::c_char) as i32))
                || (((*(text).element((next).wrapping_add(1_usize))) as i32)
                    == (('X' as libc::c_char) as i32)))
        {
            {
                let mut __tmp_74 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_74);
                (result).push(0)
            };
            {
                let mut __tmp_75 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_75);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_46(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        let mut digits: Vec<libc::c_char> = vec![0];
        let _dtor_digits = DestroyGuard::new(&raw mut digits);
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            {
                let mut __tmp_76 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_76);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_78: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_77: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_77,
                        if is_hex {
                            (&raw mut __tmp_77).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_78,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_78,
                                    )
                                );
                                __cpp2rust_group_121(
                                    &raw mut __tmp_77,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_78),
                                )
                            };
                        }
                    ))
                    .chars(),
                );
            }
        };
        if ((next) < (end))
            && (!((digits).len() <= 1))
            && (((*(text).element(next)) as i32) != (('e' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('E' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('p' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) != (('P' as libc::c_char) as i32))
        {
            {
                let mut __tmp_79 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_79);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_80 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_80);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_125(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
}
impl Destructible for std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut table_116: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
            std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
            __v
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ios_char__std_char_traits_char__ {
    pub __base: std_ios_base,
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
    tie_: *mut std_basic_ostream_char__std_char_traits_char__,
    fill_: libc::c_char,
    has_fill_: bool,
}
impl std_basic_ios_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_char__std_char_traits_char__>(
            c"St9basic_iosIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                as *mut std_basic_ios_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ios_char__std_char_traits_char__) {
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ios_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_char__std_char_traits_char__ {
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_60(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_59(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_81: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_81 = make_error_code_48(std_io_errc_stream,)
                            )),
                        );
                        __p
                    },
                    "failure",
                    [
                        ("NSt8ios_base7failureE", |__p| Box::new(__p)),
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
    pub unsafe fn setstate(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let __object = this;
            let _state: std__Ios_Iostate = {
                let _a: std__Ios_Iostate = (*this).__base.state_;
                operator_bitor_60(_a, state)
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_59(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).tie_;
    }
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_char__std_char_traits_char__,
    ) -> *mut std_basic_ostream_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let mut old: *mut std_basic_ostream_char__std_char_traits_char__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    pub unsafe fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (*this).buffer_;
    }
    pub unsafe fn fill_19(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return if (*this).has_fill_ {
            (*this).fill_
        } else {
            std_basic_ios_char__std_char_traits_char__::widen(
                LvalueRef::bind(this),
                ' ' as libc::c_char,
            )
        };
    }
    pub unsafe fn widen(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_ctype_char_::widen_10(
            LvalueRef::bind(
                &raw const (*((use_facet_44(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_61(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_59(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub unsafe fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_61(LvalueRef::bind(_a), state)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).tie_).write(std::ptr::null_mut());
        (&raw mut (*this).fill_).write(0 as libc::c_char);
        (&raw mut (*this).has_fill_).write(false);
    }
    unsafe fn init(
        this: LvalueRef<Self>,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.flags_ = {
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_54(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_85)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_82)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        std_ios_base::__swap_format(
            LvalueRef::bind(&raw mut (*this).__base),
            LvalueRef::bind(&mut (*other).__base),
        );
        swap(
            (&mut (*this).tie_).bind_lvalue(),
            (&mut (*other).tie_).bind_lvalue(),
        );
        swap(
            (&mut (*this).fill_).bind_lvalue(),
            (&mut (*other).fill_).bind_lvalue(),
        );
        swap(
            (&mut (*this).has_fill_).bind_lvalue(),
            (&mut (*other).has_fill_).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_ios_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__sentry {
    stream_: *mut std_basic_ostream_char__std_char_traits_char__,
    ok_: bool,
}
impl std_basic_ostream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).ok_).write(false);
        if (!((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )))
        .is_null()))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*stream).__vbase_ptr),
            )))
        {
            std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                ))),
            ));
        }
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            (*this).ok_ = true;
        } else if std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                4 as std__Ios_Iostate,
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_char__sentry;
        return (*this).ok_;
    }
}
impl Destructible for std_basic_ostream_char__sentry {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__sentry;
        if ((({
            let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr).__base,
            ));
            operator_bitand_53(_a, 8192 as std__Ios_Fmtflags)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            && (!((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            .is_null()))
            && ((std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*(*this).stream_).__vbase_ptr),
                ))),
            ))) == (-1_i32))
        {
            std_basic_ios_char__std_char_traits_char__::__set_state(
                LvalueRef::bind(&raw mut (*(*(*this).stream_).__vbase_ptr)),
                1 as std__Ios_Iostate,
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
}
impl std_basic_ostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_char__std_char_traits_char__>(c"So"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_ostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shl_6(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37__Bool(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        if !((std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
            &raw const (*(*this).__vbase_ptr),
        )))
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
            );
            if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    if (std_basic_streambuf_char__std_char_traits_char__::pubsync(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ))) == (-1_i32)
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                            &raw mut (*(*this).__vbase_ptr),
                        ));
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    std_basic_ios_char__std_char_traits_char__::setstate(
                        LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                        state,
                    );
                }
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __put_text(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut good: bool = true;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                let mut padding: isize = if (std_ios_base::width_11(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr).__base,
                ))) > (n)
                {
                    (std_ios_base::width_11(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ))) - (n)
                } else {
                    0_isize
                };
                let mut left: bool = (({
                    let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    ));
                    operator_bitand_53(_a, 176 as std__Ios_Fmtflags)
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || (std_basic_ostream_char__std_char_traits_char__::__pad(
                        LvalueRef::bind(this),
                        padding,
                    )))
                    && ((std_basic_streambuf_char__std_char_traits_char__::sputn(
                        LvalueRef::bind(
                            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                                LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                            )),
                        ),
                        chars,
                        n,
                    )) == (n))
                    && ((!(left))
                        || (std_basic_ostream_char__std_char_traits_char__::__pad(
                            LvalueRef::bind(this),
                            padding,
                        )));
                std_ios_base::width_12(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr).__base),
                    0_isize,
                );
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if !(good) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    1 as std__Ios_Iostate,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
    }
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_82: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_83: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_82 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_83 = char_traits_eof_100() as i32);
                        char_traits_eq_int_type_101(
                            LvalueRef::bind(&mut __tmp_82),
                            LvalueRef::bind(&mut __tmp_83),
                        )
                    }
                } {
                    return false;
                }
            }
            n.prefix_dec();
        }
        return true;
    }
    unsafe fn __insert_37__Bool(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_84: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_84 = {
                                let __object = &raw const ( * ((use_facet_45 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_2 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                            }
                        ))),
                    ))
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        std_basic_ostream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_shl_127(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut c: libc::c_char,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    return LvalueRef::bind(
        (std_basic_ostream_char__std_char_traits_char__::__put_text(
            LvalueRef::bind(&raw mut (*out)),
            (&raw mut c as *mut libc::c_char).cast_const(),
            1_isize,
        ))
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    count_: isize,
}
impl std_basic_istream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_char__std_char_traits_char__>(c"Si"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_istream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_istream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_istream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_ios_char__std_char_traits_char__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
        swap(
            ((&mut (*this).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (*this).count_ = 0_isize;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_char__std_char_traits_char__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_char__std_char_traits_char__>,
    ) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let other = other.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        std_basic_istream_char__std_char_traits_char__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_iostream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_istream_char__std_char_traits_char__,
    pub __base_1: std_basic_ostream_char__std_char_traits_char__,
}
impl std_basic_iostream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_char__std_char_traits_char__>(c"Sd"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_iostream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_iostream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_iostream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_iostream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_char__std_char_traits_char__ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_stdio_buffer_char_ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    file_: *mut ::libc::FILE,
    last_: i32,
}
impl std___cpp2rust_stdio_buffer_char_ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std___cpp2rust_stdio_buffer_char_>(
                c"St23__cpp2rust_stdio_bufferIcE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std___cpp2rust_stdio_buffer_char_>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(__this, std___cpp2rust_stdio_buffer_char_, __base)
                    as *mut std___cpp2rust_stdio_buffer_char_;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::imbue(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__
                    ),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::sync(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsgetn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::underflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            uflow: |__this| unsafe {
                std___cpp2rust_stdio_buffer_char_::uflow(LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                    std___cpp2rust_stdio_buffer_char_,
                    __base
                )
                    as *mut std___cpp2rust_stdio_buffer_char_))
            },
            pbackfail: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::pbackfail(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std___cpp2rust_stdio_buffer_char_::xsputn(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std___cpp2rust_stdio_buffer_char_::overflow(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std___cpp2rust_stdio_buffer_char_,
                        __base
                    )
                        as *mut std___cpp2rust_stdio_buffer_char_),
                    __a0,
                )
            },
        };
    pub unsafe fn sync_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::sync_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsgetn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn underflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn uflow_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::uflow_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
            __base
        )
            as *mut std_basic_streambuf_char__std_char_traits_char__))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: *const libc::c_char,
        __a1: isize,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::xsputn_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std___cpp2rust_stdio_buffer_char_>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_stdio_buffer_char_) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_stdio_buffer_char_>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_stdio_buffer_char_ {
    pub unsafe fn constructor_1(this: *mut Self, mut file: *mut ::libc::FILE) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write(file);
        (&raw mut (*this).last_).write(-1_i32);
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return if (libc::fflush((*this).file_)) == (0) {
            0
        } else {
            -1_i32
        };
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut read: isize = (c_fread(
            chars as *mut ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
        (*this).last_ = if (read) > (0_isize) {
            ((*chars.offset(((read) - (1_isize)) as isize)) as u8) as i32
        } else {
            -1_i32
        };
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut c: i32 = libc::fgetc((*this).file_);
        return if (c) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(c, (*this).file_)
        };
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        (*this).last_ = libc::fgetc((*this).file_);
        return (*this).last_;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        let mut back: i32 = if (c) == (-1_i32) { (*this).last_ } else { c };
        (*this).last_ = -1_i32;
        return if (back) == (-1_i32) {
            -1_i32
        } else {
            libc::ungetc(back, (*this).file_)
        };
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        return (c_fwrite(
            chars as *const ::libc::c_void,
            1_usize,
            n as usize,
            (*this).file_,
        )) as isize;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        if (c) == (-1_i32) {
            return if (libc::fflush((*this).file_)) == (0) {
                0
            } else {
                -1_i32
            };
        }
        return libc::fputc(c, (*this).file_);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_stdio_buffer_char_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_stdio_buffer_char_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_stdio_buffer_char_;
        std_basic_streambuf_char__std_char_traits_char__::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
}
pub static mut __cpp2rust_cout_buffer_128: std::cell::LazyCell<
    Box<std___cpp2rust_stdio_buffer_char_>,
> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std___cpp2rust_stdio_buffer_char_> = {
            let mut __v: Box<std___cpp2rust_stdio_buffer_char_> =
                Box::new(ZeroInitialization::zero_init());
            std___cpp2rust_stdio_buffer_char_::constructor_1(&raw mut *__v, c_stdout());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_128),
            ))
        });
        __static
    }
});
pub static mut cout_130: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_128,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_130),
                ))
            });
            __static
        }
    });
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
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        {
            temporary!(__tmp_85: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_85 = <std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ >::default() ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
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
            temporary!(__tmp_86: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_86, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(&raw mut __tmp_86, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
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
            temporary!(__tmp_87: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_87, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(&raw mut __tmp_87, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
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
            temporary!(__tmp_88: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_88, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(&raw mut __tmp_88, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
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
            temporary!(__tmp_89: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_89, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(&raw mut __tmp_89, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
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
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___pointer_block_std___cpp2rust_regex_automaton_std_regex_traits_char___::__VTABLE_0));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {}
pub unsafe fn make_shared_131(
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
pub unsafe fn operator_eq_132(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p =
        p.as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_eq_133(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr()
        as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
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
pub static mut icase_134: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_icase });
pub static mut nosubs_135: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_nosubs
    });
pub static mut collate_136: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_collate
    });
pub static mut ECMAScript_137: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_ECMAScript
    });
pub static mut basic_138: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_basic });
pub static mut extended_139: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_extended
    });
pub static mut awk_140: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_awk });
pub static mut grep_141: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_grep });
pub static mut egrep_142: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_egrep });
pub static mut __multiline_143: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_multiline
    });
pub static mut __polynomial_144: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_polynomial
    });
pub unsafe fn operator_bitand_145(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
}
pub unsafe fn operator_bitor_146(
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
pub static mut match_default_147: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub static mut match_not_bol_148: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bol });
pub static mut match_not_eol_149: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eol });
pub static mut match_not_bow_150: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bow });
pub static mut match_not_eow_151: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eow });
pub static mut match_not_null_152: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_null });
pub static mut match_continuous_153: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_continuous
    });
pub static mut match_prev_avail_154: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_prev_avail
    });
pub static mut format_default_155: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub unsafe fn operator_bitand_156(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitor_157(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitnot_158(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitand_assign_159(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitand_156(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_91, __tmp_90) => {
                __tmp_90.write(__tmp_91);
                __tmp_90
            }
        },
    );
}
pub unsafe fn operator_bitor_assign_160(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitor_157(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_93, __tmp_92) => {
                __tmp_92.write(__tmp_93);
                __tmp_92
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
pub static mut error_collate_161: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_collate });
pub static mut error_ctype_162: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_ctype });
pub static mut error_escape_163: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_escape });
pub static mut error_backref_164: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_backref });
pub static mut error_brack_165: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_brack });
pub static mut error_paren_166: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_paren });
pub static mut error_brace_167: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_brace });
pub static mut error_badbrace_168: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_badbrace
    });
pub static mut error_range_169: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_range });
pub static mut error_space_170: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_space });
pub static mut error_badrepeat_171: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_badrepeat
    });
pub static mut error_complexity_172: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_error_type___cpp2rust_error_complexity
    });
pub static mut error_stack_173: std::cell::LazyCell<std_regex_constants_error_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_error_type___cpp2rust_error_stack });
pub unsafe fn __cpp2rust_regex_message_174(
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
            __cpp2rust_regex_message_174(code),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_regex_constants_error_type,
        mut what: *const libc::c_char,
    ) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_regex_error>) {
        let _a0 = _a0.as_ptr() as *mut std_regex_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_regex_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
pub static mut upper_175: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 1_u32 });
pub static mut lower_176: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 2_u32 });
pub static mut alpha_177: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 4_u32 });
pub static mut digit_178: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 8_u32 });
pub static mut xdigit_179: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 16_u32 });
pub static mut space_180: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 32_u32 });
pub static mut print_181: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 64_u32 });
pub static mut graph_182: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 128_u32 });
pub static mut cntrl_183: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 256_u32 });
pub static mut punct_184: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 512_u32 });
pub static mut alnum_185: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1024_u32 });
pub static mut blank_186: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 2048_u32 });
pub static mut underscore_187: std::cell::LazyCell<u32> =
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
            let mut __tmp_94 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_94)) {
                ((__tmp_94) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_94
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_traits_char_ {
    locale_: std_locale,
}
impl std_regex_traits_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
    pub unsafe fn length(mut s: *const libc::c_char) -> usize {
        return char_traits_length_188(s) as usize;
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
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_ptr() as *mut std_locale;
        let this = this.as_ptr() as *mut std_regex_traits_char_;
        swap((loc).bind_lvalue(), (&mut (*this).locale_).bind_lvalue());
        std_locale::constructor_2(__return, LvalueRef::bind(loc));
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_regex_traits_char_>>) {
        let _a0 = _a0.as_ptr() as *const std_regex_traits_char_;
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*_a0).locale_));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_regex_traits_char_>) {
        let _a0 = _a0.as_ptr() as *mut std_regex_traits_char_;
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*_a0).locale_));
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
            temporary!(__tmp_95: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_96: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_97: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_95,
                    Constructor::construct(&raw mut __tmp_95, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_96,
                    Constructor::construct(&raw mut __tmp_96, ((last).bind_lvalue_const(),))
                );
                temporary!(__tmp_97 = CxxAllocator::zero_init());
                basic_string_construct_189(
                    __return,
                    ParameterObject::bind(&mut __tmp_95),
                    ParameterObject::bind(&mut __tmp_96),
                    LvalueRef::bind(&mut __tmp_97),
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
                    let mut __tmp_98 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *const libc::c_char),
                        )
                    };
                    (key).pop();
                    (key).push(__tmp_98);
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
                    let mut __tmp_99 = { std___cpp2rust_regex_ctype::to_lower_3(*first) };
                    (key).pop();
                    (key).push(__tmp_99);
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
                    let mut __tmp_100 =
                        { std___cpp2rust_regex_ctype::narrow_7(*first, '\0' as libc::c_char) };
                    (name).pop();
                    (name).push(__tmp_100);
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
                        let mut __tmp_101 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_190))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_101,
                                (0..).take_while(|&i| *(__tmp_101).add(i) != 0).count() + 1,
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
                        let mut __tmp_102 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut more_names_191))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_102,
                                (0..).take_while(|&i| *(__tmp_102).add(i) != 0).count() + 1,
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
                        let mut __tmp_103 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut last_names_192))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_103,
                                (0..).take_while(|&i| *(__tmp_103).add(i) != 0).count() + 1,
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
                    let mut __tmp_104 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_7(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_104);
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
                        let mut __tmp_105 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_193))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_105,
                                (0..).take_while(|&i| *(__tmp_105).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_194))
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_traits_wchar_t_ {
    locale_: std_locale,
}
impl std_regex_traits_wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_locale::constructor_1(&raw mut (*this).locale_);
    }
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
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_ptr() as *mut std_locale;
        let this = this.as_ptr() as *mut std_regex_traits_wchar_t_;
        swap((loc).bind_lvalue(), (&mut (*this).locale_).bind_lvalue());
        std_locale::constructor_2(__return, LvalueRef::bind(loc));
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        std_locale::constructor_2(__return, LvalueRef::bind(&(*this).locale_));
        return;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_regex_traits_wchar_t_>>) {
        let _a0 = _a0.as_ptr() as *const std_regex_traits_wchar_t_;
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*_a0).locale_));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_regex_traits_wchar_t_>) {
        let _a0 = _a0.as_ptr() as *mut std_regex_traits_wchar_t_;
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*_a0).locale_));
    }
    pub unsafe fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        {
            temporary!(__tmp_106: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(__return, first , last , LvalueRef::bind(temporary!(__tmp_106 = CxxAllocator::zero_init() ) ))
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
                    let mut __tmp_107 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_8(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_107);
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
                        let mut __tmp_108 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_195))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_108,
                                (0..).take_while(|&i| *(__tmp_108).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_196))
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
        Constructor::construct(&raw mut (*this).range_firsts, ());
        Constructor::construct(&raw mut (*this).range_lasts, ());
        Constructor::construct(&raw mut (*this).equivalences, ());
        (&raw mut (*this).classes).write(0_u32);
        Constructor::construct(&raw mut (*this).negated_classes, ());
        Constructor::construct(&raw mut (*this).cache, ());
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 8 as std_regex_constants_syntax_option_type)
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
            temporary!(__tmp_109: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*symbol) = std::mem::replace(
                    &mut (*(temporary!(__tmp_109, {
                        let _first: *const libc::c_char = (*name).as_ptr();
                        let _last: *const libc::c_char =
                            (*name).as_ptr().offset(((*name).len() - 1) as isize);
                        std_regex_traits_char_::lookup_collatename_7_const_char_ptr(
                            LvalueRef::bind(&raw const (*traits)),
                            &raw mut __tmp_109,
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
            temporary!(__tmp_110: Vec<libc::c_char> = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).equivalences).bind_lvalue(),
                (temporary!(__tmp_110, {
                    let _first: *const libc::c_char = (symbol).as_ptr();
                    let _last: *const libc::c_char =
                        (symbol).as_ptr().offset(((symbol).len() - 1) as isize);
                    std_regex_traits_char_::transform_primary_6_const_char_ptr(
                        LvalueRef::bind(&raw const (*traits)),
                        &raw mut __tmp_110,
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
                    operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 8 as std_regex_constants_syntax_option_type)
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
                temporary!(__tmp_111: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_112: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_111 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_112 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_111) , ParameterObject::bind(& mut __tmp_112) , )
                }
            });
            return {
                temporary!(__tmp_114: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_115: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_113: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_117: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_118: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_116: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( ( *temporary!(__tmp_113,   { temporary!(__tmp_114 = RandomAccessIterator::Vec((from ).as_ptr().cast_mut()) ); temporary!(__tmp_115 = RandomAccessIterator::Vec((from ).as_ptr().add((from ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_113 , ParameterObject::bind(& mut __tmp_114) , ParameterObject::bind(& mut __tmp_115) , ) }   )   ).compare_chars((key ).chars()).is_le() ) && ( (key ).compare_chars(( *temporary!(__tmp_116,   { temporary!(__tmp_117 = RandomAccessIterator::Vec((to ).as_ptr().cast_mut()) ); temporary!(__tmp_118 = RandomAccessIterator::Vec((to ).as_ptr().add((to ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_116 , ParameterObject::bind(& mut __tmp_117) , ParameterObject::bind(& mut __tmp_118) , ) }   )   ).chars()).is_le() )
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
                temporary!(__tmp_119: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_120: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_119 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_120 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_119) , ParameterObject::bind(& mut __tmp_120) , )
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
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 8 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            object!(
                from,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |from| {
                    temporary!(__tmp_121: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from, 1_usize , first , LvalueRef::bind(temporary!(__tmp_121 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_122: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to, 1_usize , last , LvalueRef::bind(temporary!(__tmp_122 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_123: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_123 = CxxAllocator::zero_init() ) ))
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
                temporary!(__tmp_124: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                temporary!(__tmp_125: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_124, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const from ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const from ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_124,
                            _first,
                            _last,
                        )
                    });
                    operator_le_14(LvalueRef::bind(&mut __tmp_124), LvalueRef::bind(&key))
                }) && ({
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & key ;
                    temporary!(__tmp_125, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const to ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const to ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_125,
                            _first,
                            _last,
                        )
                    });
                    operator_le_14(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_125))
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
                    temporary!(__tmp_126: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_126 = CxxAllocator::zero_init() ) ))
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
                            operator_eq_13(LvalueRef::bind(_a), LvalueRef::bind(&key))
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
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&(*_a0).range_firsts).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&(*_a0).range_lasts).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&(*_a0).equivalences).bind_lvalue_const(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&(*_a0).negated_classes).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).cache,
            ((&(*_a0).cache).bind_lvalue_const(),),
        );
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
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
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
        Constructor::construct(&raw mut (*this).matchers, ());
        std_regex_traits_char_::constructor_3(&raw mut (*this).traits, LvalueRef::bind(traits));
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&(*_a0).states).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&(*_a0).matchers).bind_lvalue_const(),),
        );
        std_regex_traits_char_::constructor_3(
            &raw mut (*this).traits,
            LvalueRef::bind(&(*_a0).traits),
        );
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
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        std_regex_traits_char_::constructor_4(
            &raw mut (*this).traits,
            RvalueRef::bind(&mut (*_a0).traits),
        );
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
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&(*_a0).matchers).bind_lvalue_const(),),
        );
        std_regex_traits_wchar_t_::constructor_3(
            &raw mut (*this).traits,
            LvalueRef::bind(&(*_a0).traits),
        );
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
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        std_regex_traits_wchar_t_::constructor_4(
            &raw mut (*this).traits,
            RvalueRef::bind(&mut (*_a0).traits),
        );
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
        (&raw mut (*this).text_).write((*text).clone());
        (&raw mut (*this).position_).write(0_usize);
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).special_).write({
            let mut __tmp_127 = { std___cpp2rust_regex_scanner_char_::special_characters(flags) };
            std::slice::from_raw_parts(
                __tmp_127,
                (0..).take_while(|&i| *(__tmp_127).add(i) != 0).count() + 1,
            )
            .to_vec()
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c"^$\\.*+?()[]{}|".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_145(_a, 32 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c".[\\*^$".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_145(_a, 256 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return c".[\\*^$\n".as_ptr();
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = flags;
            operator_bitand_145(_a, 512 as std_regex_constants_syntax_option_type)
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
    }
    unsafe fn is_basic(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_145(_a, {
                let _a: std_regex_constants_syntax_option_type =
                    32 as std_regex_constants_syntax_option_type;
                operator_bitor_146(_a, 256 as std_regex_constants_syntax_option_type)
            })
        }) as u32)
            != (0_u32);
    }
    unsafe fn is_awk(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_scanner_char_;
        return (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags_;
            operator_bitand_145(_a, 128 as std_regex_constants_syntax_option_type)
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
        basic_string_assign_197(LvalueRef::bind(&mut (*this).value), 1_usize, c);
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
            operator_bitand_145(_a, 2 as std_regex_constants_syntax_option_type)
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
        basic_string_assign_197(LvalueRef::bind(&mut (*this).value), 1_usize, first);
        'loop_: while std___cpp2rust_regex_scanner_char_::next_is_digit(LvalueRef::bind(
            (this).cast_const(),
        )) {
            {
                let mut __tmp_128 = { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                ((*this).value).pop();
                ((*this).value).push(__tmp_128);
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
                        let mut __tmp_129 =
                            { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                        ((*this).value).pop();
                        ((*this).value).push(__tmp_129);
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
            basic_string_assign_197(LvalueRef::bind(&mut (*this).value), 1_usize, c);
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
                            let mut __tmp_130 =
                                { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                            ((*this).value).pop();
                            ((*this).value).push(__tmp_130);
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
                let mut __tmp_131 = { (&mut (*this)).text_[(*this).position_.postfix_inc()] };
                ((*this).value).pop();
                ((*this).value).push(__tmp_131);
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
                            *std::cell::LazyCell::force_mut(&mut *&raw mut error_ctype_162)
                        } else {
                            *std::cell::LazyCell::force_mut(&mut *&raw mut error_collate_161)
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
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        (&raw mut (*this).position_).write((*_a0).position_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).special_).write(std::mem::replace(&mut (*_a0).special_, vec![0]));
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
            temporary!(__tmp_132: std_regex_constants_syntax_option_type = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_132 =
                        std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags,)
                );
                make_shared_131(
                    &raw mut (*this).automaton,
                    RvalueRef::bind(&mut __tmp_132),
                    LvalueRef::bind(traits),
                )
            }
        };
        (&raw mut (*this).flags_)
            .write(std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags));
        std___cpp2rust_regex_scanner_char_::constructor_1(
            &raw mut (*this).scanner_,
            LvalueRef::bind(text),
            std___cpp2rust_regex_compiler_std_regex_traits_char__::validate(flags),
        );
        (&raw mut (*this).value_).write(vec![0]);
        Constructor::construct(&raw mut (*this).stack_, ());
        Constructor::construct(&raw mut (*this).open_, ());
        Constructor::construct(&raw mut (*this).copies_, ());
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
            temporary!(__tmp_133: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_133 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                        LvalueRef::bind(this),
                    )
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut all),
                    LvalueRef::bind(&mut __tmp_133),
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
            operator_bitand_145(_a, {
                let _a: std_regex_constants_syntax_option_type = {
                    let _a: std_regex_constants_syntax_option_type = {
                        let _a: std_regex_constants_syntax_option_type = {
                            let _a: std_regex_constants_syntax_option_type = {
                                let _a: std_regex_constants_syntax_option_type =
                                    16 as std_regex_constants_syntax_option_type;
                                operator_bitor_146(_a, 32 as std_regex_constants_syntax_option_type)
                            };
                            operator_bitor_146(_a, 64 as std_regex_constants_syntax_option_type)
                        };
                        operator_bitor_146(_a, 128 as std_regex_constants_syntax_option_type)
                    };
                    operator_bitor_146(_a, 256 as std_regex_constants_syntax_option_type)
                };
                operator_bitor_146(_a, 512 as std_regex_constants_syntax_option_type)
            })
        };
        if (grammar as u32) == (0_u32) {
            return {
                let _a: std_regex_constants_syntax_option_type = flags;
                operator_bitor_146(_a, 16 as std_regex_constants_syntax_option_type)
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
        CxxVector::resize_value((& mut ( * this ) . copies_ ).bind_lvalue(),  (( * std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . automaton ) , ) ) . states ).size()  , (& mut (  - 1_i32 as i64   )).bind_lvalue_const()) ;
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
                        (mut __tmp_134,) => &mut *((*this).copies_).element(__tmp_134),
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
                        (mut __tmp_135,) => &mut *((*this).copies_).element(__tmp_135),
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
            temporary!(__tmp_136: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_137: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _self_: *mut Vec<libc::c_char> = &mut (*this).value_;
                temporary!(
                    __tmp_136 = RandomAccessIterator::Vec(((*this).scanner_.value).as_mut_ptr())
                );
                temporary!(
                    __tmp_137 = RandomAccessIterator::Vec(
                        ((*this).scanner_.value)
                            .as_mut_ptr()
                            .add(((*this).scanner_.value).len() - 1)
                    )
                );
                basic_string_assign_198(
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_136),
                    ParameterObject::bind(&mut __tmp_137),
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
                temporary!(__tmp_138: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_138 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                            LvalueRef::bind(this),
                        )
                    );
                    std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                        LvalueRef::bind(__object),
                        LvalueRef::bind(&mut all),
                        LvalueRef::bind(&mut __tmp_138),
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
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
                        temporary!(__tmp_139: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                        {
                            let __object = this;
                            temporary!(
                                __tmp_139 =
                                    std___cpp2rust_regex_compiler_std_regex_traits_char__::clone(
                                        LvalueRef::bind(this),
                                        LvalueRef::bind(&body),
                                    )
                            );
                            std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut all),
                                LvalueRef::bind(&mut __tmp_139),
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
                            temporary!(__tmp_140: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
                            {
                                let __object = this;
                                temporary!(__tmp_140, std___cpp2rust_regex_compiler_std_regex_traits_char___sequence::constructor_2(&raw mut __tmp_140, std___cpp2rust_regex_compiler_std_regex_traits_char__::repeat ( LvalueRef::bind(this ) , end , copy . start , is_lazy , ) , copy . end ) );
                                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                                    LvalueRef::bind(__object),
                                    LvalueRef::bind(&mut all),
                                    LvalueRef::bind(&mut __tmp_140),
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
            temporary!(__tmp_141: std___cpp2rust_regex_compiler_std_regex_traits_char___sequence = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_141 = std___cpp2rust_regex_compiler_std_regex_traits_char__::pop(
                        LvalueRef::bind(this),
                    )
                );
                std___cpp2rust_regex_compiler_std_regex_traits_char__::append_8(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut all),
                    LvalueRef::bind(&mut __tmp_141),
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
                temporary!(__tmp_142: std___cpp2rust_regex_matcher_std_regex_traits_char__ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    temporary!(
                        __tmp_142,
                        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_1(
                            &raw mut __tmp_142,
                            if (({
                                let _a: std_regex_constants_syntax_option_type = (*this).flags_;
                                operator_bitand_145(
                                    _a,
                                    16 as std_regex_constants_syntax_option_type,
                                )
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
                        LvalueRef::bind(&mut __tmp_142),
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
            operator_bitand_145(_a, 1024 as std_regex_constants_syntax_option_type)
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
            basic_string_assign_197(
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
            basic_string_assign_197(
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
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
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).scanner_).write((*_a0).scanner_.clone());
        (&raw mut (*this).value_).write(((*_a0).value_).clone());
        Constructor::construct(
            &raw mut (*this).stack_,
            ((&(*_a0).stack_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).open_,
            ((&(*_a0).open_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).copies_,
            ((&(*_a0).copies_).bind_lvalue_const(),),
        );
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
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std___cpp2rust_regex_scanner_char_::constructor_4(
            &raw mut (*this).scanner_,
            RvalueRef::bind(&mut (*_a0).scanner_),
        );
        (&raw mut (*this).value_).write(std::mem::replace(&mut (*_a0).value_, vec![0]));
        Constructor::construct(
            &raw mut (*this).stack_,
            ((&mut (*_a0).stack_).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).open_, ((&mut (*_a0).open_).bind_rvalue(),));
        Constructor::construct(
            &raw mut (*this).copies_,
            ((&mut (*_a0).copies_).bind_rvalue(),),
        );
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
        std_regex_traits_char_::constructor_1(&raw mut (*this).traits_);
        (&raw mut (*this).automaton_).write(
            <std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>::default(),
        );
        {
            temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_143 = std::slice::from_raw_parts(
                        s,
                        (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_143),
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
        std_regex_traits_char_::constructor_3(
            &raw mut (*this).traits_,
            LvalueRef::bind(&(*other).traits_),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_char__std_regex_traits_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        (&raw mut (*this).flags_).write((*other).flags_);
        std_regex_traits_char_::constructor_4(
            &raw mut (*this).traits_,
            RvalueRef::bind(&mut (*other).traits_),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
    }
    pub unsafe fn assign_16(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
        mut flags: std_regex_constants_syntax_option_type,
    ) -> LvalueRef<std_basic_regex_char__std_regex_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        {
            temporary!(__tmp_144: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_144 = std::slice::from_raw_parts(
                        s,
                        (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                std_basic_regex_char__std_regex_traits_char__::compile(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&mut __tmp_144),
                    flags,
                )
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn imbue(
        this: LvalueRef<Self>,
        __return: *mut std_locale,
        loc: ParameterObject<std_locale>,
    ) {
        let loc = loc.as_ptr() as *mut std_locale;
        let this = this.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::reset(
            LvalueRef::bind(&raw mut (*this).automaton_),
        );
        {
            temporary!(__tmp_145: std_locale = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*this).traits_;
                temporary!(
                    __tmp_145,
                    std_locale::constructor_2(&raw mut __tmp_145, LvalueRef::bind(loc))
                );
                std_regex_traits_char_::imbue(
                    LvalueRef::bind(__object),
                    __return,
                    ParameterObject::bind(&mut __tmp_145),
                )
            }
        };
        return;
    }
    pub unsafe fn getloc(this: LvalueRef<Const<Self>>, __return: *mut std_locale) {
        let this = this.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        std_regex_traits_char_::getloc(LvalueRef::bind(&raw const (*this).traits_), __return);
        return;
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
        std_regex_traits_wchar_t_::constructor_3(
            &raw mut (*this).traits_,
            LvalueRef::bind(&(*other).traits_),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).flags_).write((*other).flags_);
        std_regex_traits_wchar_t_::constructor_4(
            &raw mut (*this).traits_,
            RvalueRef::bind(&mut (*other).traits_),
        );
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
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
}
pub unsafe fn __cpp2rust_regex_run_221(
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
        operator_eq_132(LvalueRef::bind(_p), std::ptr::null_mut())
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
                    match_.first = next_222(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_222(first, (*(executor.results).element(i)).second as isize);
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
pub unsafe fn __cpp2rust_regex_run_223(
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
        operator_eq_133(LvalueRef::bind(_p), std::ptr::null_mut())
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
                    match_.first = next_224(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_224(first, (*(executor.results).element(i)).second as isize);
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
pub unsafe fn __cpp2rust_regex_run_225(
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
        operator_eq_132(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ ) ) ;
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_146: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_147: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor, ParameterObject::bind(temporary!(__tmp_146, Constructor::construct( &raw mut __tmp_146 , ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_147, Constructor::construct( &raw mut __tmp_147 , ((last ).bind_lvalue_const(),)) )) , LvalueRef::bind(automaton ), flags )  });
    if !(if whole {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_ ( LvalueRef::bind(&raw mut executor ) , )
    } else {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::search ( LvalueRef::bind(&raw mut executor ) , )
    }) {
        {
            temporary!(__tmp_148: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_149: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_148,
                    Constructor::construct(&raw mut __tmp_148, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_149,
                    Constructor::construct(&raw mut __tmp_149, ((last).bind_lvalue_const(),))
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_148) , ParameterObject::bind(& mut __tmp_149) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_150: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_151: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_150,
                Constructor::construct(&raw mut __tmp_150, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_151,
                Constructor::construct(&raw mut __tmp_151, ((last).bind_lvalue_const(),))
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_150) , ParameterObject::bind(& mut __tmp_151) , ( * automaton ) . subexpressions , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_153: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_152: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.first).bind_lvalue(),
                            (temporary!(__tmp_152, {
                                temporary!(
                                    __tmp_153,
                                    Constructor::construct(
                                        &raw mut __tmp_153,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_226(
                                    &raw mut __tmp_152,
                                    ParameterObject::bind(&mut __tmp_153),
                                    (*(executor.results).element(i)).first as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_ptr()
                    };
                    {
                        temporary!(__tmp_155: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_154: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.second).bind_lvalue(),
                            (temporary!(__tmp_154, {
                                temporary!(
                                    __tmp_155,
                                    Constructor::construct(
                                        &raw mut __tmp_155,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_226(
                                    &raw mut __tmp_154,
                                    ParameterObject::bind(&mut __tmp_155),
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).ready_).write(false);
        (&raw mut (*this).begin_).write(std::ptr::null());
        Constructor::construct(&raw mut (*this).matches_, ());
        (&raw mut (*this).prefix_).write(<std_sub_match_const_char_ptr_>::default());
        (&raw mut (*this).suffix_).write(<std_sub_match_const_char_ptr_>::default());
        (&raw mut (*this).unmatched_).write(<std_sub_match_const_char_ptr_>::default());
    }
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
impl std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ { pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return LvalueRef ::bind ( if   ( i ) < ( (( * this ) . matches_ ).size() )   {   & (*(( * this ) . matches_ ).element( i  )) as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } else {   & ( * this ) . unmatched_ as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } ) ;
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
(&raw mut (*this).prefix_).write(( * _a0 ) . prefix_ .clone() ); (&raw mut (*this).suffix_).write(( * _a0 ) . suffix_ .clone() ); (&raw mut (*this).unmatched_).write(( * _a0 ) . unmatched_ .clone() ); } }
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
        Constructor::construct(&raw mut (*this).results, ((*automaton).subexpressions,));
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        (&raw mut (*this).text_).write(vec![0]);
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_227(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        Constructor::construct(&raw mut (*this).captures_, ((*automaton).subexpressions,));
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(&raw mut (*this).frames_, ());
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_159(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_157(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_158(_a)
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
            operator_bitand_156(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_160(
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
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
                    operator_bitand_156(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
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
            Constructor::construct(repeat_position, (((*this).repeat_position_).size(),))
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            Constructor::construct(repeat_count, (((*this).repeat_count_).size(),))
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_145(_a, 2048 as std_regex_constants_syntax_option_type)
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
                operator_bitand_156(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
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
                operator_bitand_156(_a, 2 as std_regex_constants_match_flag_type)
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
                operator_bitand_156(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_156(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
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
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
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
        Constructor::construct(&raw mut (*this).results, ((*automaton).subexpressions,));
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            &raw mut (*this).text_,
        );
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_228(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        Constructor::construct(&raw mut (*this).captures_, ((*automaton).subexpressions,));
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(&raw mut (*this).frames_, ());
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_159(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_157(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_158(_a)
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
            operator_bitand_156(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_160(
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
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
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
            operator_bitand_145(_a, 1 as std_regex_constants_syntax_option_type)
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
                    operator_bitand_156(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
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
            Constructor::construct(repeat_position, (((*this).repeat_position_).size(),))
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            Constructor::construct(repeat_count, (((*this).repeat_count_).size(),))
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
            operator_bitand_145(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_145(_a, 2048 as std_regex_constants_syntax_option_type)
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
                operator_bitand_156(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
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
                operator_bitand_156(_a, 2 as std_regex_constants_match_flag_type)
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
                operator_bitand_156(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_156(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_156(_a, 128 as std_regex_constants_match_flag_type)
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
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            &raw mut (*this).text_,
            LvalueRef::bind(&(*_a0).text_),
        );
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&(*_a0).captures_).bind_lvalue_const(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&(*_a0).repeat_position_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&(*_a0).repeat_count_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&(*_a0).frames_).bind_lvalue_const(),),
        );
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
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            &raw mut (*this).text_,
            RvalueRef::bind(&mut (*_a0).text_),
        );
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
    }
}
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
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<libc::c_char> >, last: ParameterObject<RandomAccessIterator<libc::c_char> >, automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__ >>, mut flags: std_regex_constants_match_flag_type , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let automaton =  automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).results , ( ( * automaton ) . subexpressions  ,)) ;
(&raw mut (*this).automaton_).write(automaton ); Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).text_).write(vec![0] ); (&raw mut (*this).begin_).write(0_i64 ); { temporary!(__tmp_156: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_157: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());(&raw mut (*this).end_).write(  ( { temporary!(__tmp_156, Constructor::construct( &raw mut __tmp_156 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_157, Constructor::construct( &raw mut __tmp_157 , ((last ).bind_lvalue_const(),)) ); distance_229 ( ParameterObject::bind(& mut __tmp_156) , ParameterObject::bind(& mut __tmp_157) , ) } ) as i64   ); } (&raw mut (*this).current_).write(0_i64 ); Constructor::construct( &raw mut (*this).captures_ , ( ( * automaton ) . subexpressions  ,)) ;
(&raw mut (*this).flags_).write(flags ); (&raw mut (*this).whole_).write(false ); (&raw mut (*this).found_).write(false ); (&raw mut (*this).longest_).write(  - 1_i32 as i64   ); Constructor::construct( &raw mut (*this).repeat_position_ , ( (( * automaton ) . states ).size()  ,)) ;
Constructor::construct( &raw mut (*this).repeat_count_ , ( (( * automaton ) . states ).size()  ,)) ;
Constructor::construct( &raw mut (*this).frames_ , ()) ;
if   (   (   { let _a: std_regex_constants_match_flag_type  = flags ; operator_bitand_156 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   {   { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitand_assign_159 ( LvalueRef ::bind ( _a ) ,   { let _a: std_regex_constants_match_flag_type  =     { let _a: std_regex_constants_match_flag_type  =  1 as std_regex_constants_match_flag_type   ; operator_bitor_157 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }     ; operator_bitnot_158 ( _a , ) }   , ) }   ;
} { temporary!(__tmp_158: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_158, Constructor::construct( &raw mut __tmp_158 , ((last ).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_158) , RandomAccessIteratorTag , ) }   } ;
} pub unsafe fn match_ ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; ( * this ) . whole_ = true ;
return std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) ;
} pub unsafe fn search ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) { return true ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} ( { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitor_assign_160 ( LvalueRef ::bind ( _a ) ,  128 as std_regex_constants_match_flag_type   , ) } ) ;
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
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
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
} let icase : bool =   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ;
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
} unsafe fn accept ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   ( ( * this ) . whole_ ) && (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { ;
return ;
;
} ( * this ) . found_ = true ;
if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} else if   ( ( * this ) . longest_ ) < ( ( * this ) . current_ )   { ( * this ) . longest_ = ( * this ) . current_ ;
CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} } unsafe fn look_ahead ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; object!(results_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |results_before| Constructor::construct( results_before , ((& mut ( * this ) . results ).bind_lvalue_const(),)) ); ;
;
object!(captures_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |captures_before| Constructor::construct( captures_before , ((& mut ( * this ) . captures_ ).bind_lvalue_const(),)) ); ;
;
object!(repeat_position,  CxxVector<i64>  , |repeat_position| Constructor::construct( repeat_position , ( (( * this ) . repeat_position_ ).size()  ,)) ); ;
;
object!(repeat_count,  CxxVector<i32>  , |repeat_count| Constructor::construct( repeat_count , ( (( * this ) . repeat_count_ ).size()  ,)) ); ;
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
} unsafe fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) && (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_145 ( _a ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) ;
} unsafe fn ends_line ( mut c : libc::c_char , ) -> bool { return (   (   c as i32   ) == (   ( '\n' as libc::c_char ) as i32   )   ) || (   (   c as i32   ) == (   ( '\r' as libc::c_char ) as i32   )   ) ;
} unsafe fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   { if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   { return true ;
} } return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) , ) ) ;
} unsafe fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   { return   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   ;
} return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   , ) ) ;
} unsafe fn is_word ( this: LvalueRef<Const<Self>> , mut c : libc::c_char , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let name : [ libc::c_char ; 1] = [   ( 'w' as libc::c_char ) as libc::c_char   , ] ;
;
;
return   { let __object = &raw const ( * ( * this ) . automaton_ ) . traits ; let _mask: u32  =   { let _first: *const libc::c_char  = name .as_ptr() ; let _last: *const libc::c_char  = name .as_ptr() . offset ( ( 1 ) as isize ) ; std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , _first , _last , false , ) }   ; std_regex_traits_char_::isctype ( LvalueRef::bind(__object) , c , _mask , ) }   ;
} unsafe fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { return false ;
} let left : bool = (   (   ( ( * this ) . current_ ) != ( ( * this ) . begin_ )   ) || (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_156 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) && (   { let __object = this ; let _c: libc::c_char  = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
let right : bool = (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   ) && (   { let __object = this ; let _c: libc::c_char  =   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
return   (   left as i32   ) != (   right as i32   )   ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).results , ((& mut ( * _a0 ) . results ).bind_rvalue(),)) ;
(&raw mut (*this).automaton_).write(( * _a0 ) . automaton_ ); Constructor::construct( &raw mut (*this).first_ , ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).text_).write(std::mem::replace( &mut ( * _a0 ) . text_  , vec![0]) ); (&raw mut (*this).begin_).write(( * _a0 ) . begin_ ); (&raw mut (*this).end_).write(( * _a0 ) . end_ ); (&raw mut (*this).current_).write(( * _a0 ) . current_ ); Constructor::construct( &raw mut (*this).captures_ , ((& mut ( * _a0 ) . captures_ ).bind_rvalue(),)) ;
(&raw mut (*this).flags_).write(( * _a0 ) . flags_ ); (&raw mut (*this).whole_).write(( * _a0 ) . whole_ ); (&raw mut (*this).found_).write(( * _a0 ) . found_ ); (&raw mut (*this).longest_).write(( * _a0 ) . longest_ ); Constructor::construct( &raw mut (*this).repeat_position_ , ((& mut ( * _a0 ) . repeat_position_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).repeat_count_ , ((& mut ( * _a0 ) . repeat_count_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).frames_ , ((& mut ( * _a0 ) . frames_ ).bind_rvalue(),)) ;
} }
pub unsafe fn regex_match_230(
    mut s: *const libc::c_char,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    object!(results, std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_1());
    return {
        let _first: *const libc::c_char = s;
        let _last: *const libc::c_char = s.offset((std_regex_traits_char_::length(s)) as isize);
        __cpp2rust_regex_run_221(
            _first,
            _last,
            LvalueRef::bind(&mut results),
            LvalueRef::bind(re),
            flags,
            true,
        )
    };
}
static mut names_190: std::cell::LazyCell<[*const libc::c_char; 65]> =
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
static mut more_names_191: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut last_names_192: std::cell::LazyCell<[*const libc::c_char; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"left-curly-bracket".as_ptr(),
            c"vertical-line".as_ptr(),
            c"right-curly-bracket".as_ptr(),
            c"tilde".as_ptr(),
            c"DEL".as_ptr(),
        ]
    });
static mut names_193: std::cell::LazyCell<[*const libc::c_char; 15]> =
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
static mut masks_194: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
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
static mut names_195: std::cell::LazyCell<[*const libc::c_char; 15]> =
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
static mut masks_196: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(
        re,
        std_basic_regex_char__std_regex_traits_char__::constructor_2(
            c"a+".as_ptr(),
            16 as std_regex_constants_syntax_option_type
        )
    );
    object!(old, std_locale, |old| {
        temporary!(__tmp_159: std_locale = ZeroInitialization::zero_init());
        {
            let __object = &raw mut re;
            temporary!(
                __tmp_159,
                std_locale::constructor_2(
                    &raw mut __tmp_159,
                    LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale)
                )
            );
            std_basic_regex_char__std_regex_traits_char__::imbue(
                LvalueRef::bind(__object),
                old,
                ParameterObject::bind(&mut __tmp_159),
            )
        }
    });
    {
        temporary!(__tmp_160: std_locale = ZeroInitialization::zero_init());
        temporary!(__tmp_161: std_locale = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let __object =
                    &raw mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                        LvalueRef::bind(
                            &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                &mut *&raw mut cout_130,
                            )),
                        ),
                        {
                            let __object = &raw const old;
                            temporary!(__tmp_160, std_locale::constructor_1(&raw mut __tmp_160));
                            std_locale::operator_eq(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut __tmp_160),
                            )
                        },
                    ))
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                let _value: bool = std_locale::operator_eq(
                    LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_161,
                            std_basic_regex_char__std_regex_traits_char__::getloc(
                                LvalueRef::bind(&raw const re),
                                &raw mut __tmp_161,
                            )
                        ))),
                    ),
                    LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
                );
                std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_127(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    std_basic_regex_char__std_regex_traits_char__::assign_16(
        LvalueRef::bind(&raw mut re),
        c"b+".as_ptr(),
        16 as std_regex_constants_syntax_option_type,
    );
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let __object =
                &raw mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(
                        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_130)),
                    ),
                    regex_match_230(
                        c"bbb".as_ptr(),
                        LvalueRef::bind(&re),
                        0 as std_regex_constants_match_flag_type,
                    ),
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            let _value: bool = regex_match_230(
                c"aaa".as_ptr(),
                LvalueRef::bind(&re),
                0 as std_regex_constants_match_flag_type,
            );
            std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(__object),
                _value,
            )
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_127(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    object!(t, std_regex_traits_wchar_t_::constructor_1());
    {
        temporary!(__tmp_163: std_locale = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std_locale = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_162, {
                let __object = &raw mut t;
                temporary!(__tmp_163, std_locale::constructor_1(&raw mut __tmp_163));
                std_regex_traits_wchar_t_::imbue(
                    LvalueRef::bind(__object),
                    &raw mut __tmp_162,
                    ParameterObject::bind(&mut __tmp_163),
                )
            });
        }
    };
    {
        temporary!(__tmp_164: std_locale = ZeroInitialization::zero_init());
        temporary!(__tmp_165: std_locale = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                    LvalueRef::bind(
                        &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_130)),
                    ),
                    {
                        let __object = &(*(temporary!(
                            __tmp_164,
                            std_regex_traits_wchar_t_::getloc(
                                LvalueRef::bind(&raw const t),
                                &raw mut __tmp_164,
                            )
                        )));
                        temporary!(__tmp_165, std_locale::constructor_1(&raw mut __tmp_165));
                        std_locale::operator_eq(
                            LvalueRef::bind(__object),
                            LvalueRef::bind(&mut __tmp_165),
                        )
                    },
                ))
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_127(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    0
}
pub unsafe fn advance_by_231(
    it: LvalueRef<*const libc::c_char>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_by_232(
    it: LvalueRef<*const i32>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const i32;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_by_233(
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
pub unsafe fn advance_234(it: LvalueRef<*const libc::c_char>, mut n: i64) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    advance_by_231(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_235(it: LvalueRef<*const i32>, mut n: i64) {
    let it = it.as_ptr() as *mut *const i32;
    advance_by_232(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_236(it: LvalueRef<RandomAccessIterator<libc::c_char>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_by_233(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_237(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_between_238(
    mut first: *const i32,
    mut last: *const i32,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_between_239(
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
pub unsafe fn distance_227(mut first: *const libc::c_char, mut last: *const libc::c_char) -> isize {
    return distance_between_237(first, last, RandomAccessIteratorTag);
}
pub unsafe fn distance_228(mut first: *const i32, mut last: *const i32) -> isize {
    return distance_between_238(first, last, RandomAccessIteratorTag);
}
pub unsafe fn distance_229(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        temporary!(__tmp_166: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_167: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_166,
                Constructor::construct(&raw mut __tmp_166, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_167,
                Constructor::construct(&raw mut __tmp_167, ((last).bind_lvalue_const(),))
            );
            distance_between_239(
                ParameterObject::bind(&mut __tmp_166),
                ParameterObject::bind(&mut __tmp_167),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn next_222(mut it: *const libc::c_char, mut n: isize) -> *const libc::c_char {
    advance_234(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn next_224(mut it: *const i32, mut n: isize) -> *const i32 {
    advance_235(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn next_226(
    __return: *mut RandomAccessIterator<libc::c_char>,
    it: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut n: isize,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_236(LvalueRef::bind(it), n as i64);
    Constructor::construct(__return, ((it).bind_rvalue(),));
    return;
}
pub unsafe fn basic_string_construct_124(
    __return: *mut Vec<libc::c_char>,
    mut first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    mut last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = & first ;
        operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let mut __tmp_168 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_168);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_189(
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
                let mut __tmp_169 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_169);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_240(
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
                let mut __tmp_170 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_170);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_rbegin_122(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_171: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_171 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_123(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_172: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_172 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_assign_197(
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
pub unsafe fn basic_string_assign_198(
    self_: LvalueRef<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_174: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_175: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_176: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_173: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_) = std::mem::replace(
                &mut (*(temporary!(__tmp_173, {
                    temporary!(
                        __tmp_174,
                        Constructor::construct(&raw mut __tmp_174, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_175,
                        Constructor::construct(&raw mut __tmp_175, ((last).bind_lvalue_const(),))
                    );
                    temporary!(__tmp_176 = CxxAllocator::zero_init());
                    basic_string_construct_240(
                        &raw mut __tmp_173,
                        ParameterObject::bind(&mut __tmp_174),
                        ParameterObject::bind(&mut __tmp_175),
                        LvalueRef::bind(&mut __tmp_176),
                    )
                }))),
                vec![0],
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_126(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_178: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_178 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_177,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_177).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_179: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_179 = vec![c; (1_usize) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_operator_EqualEqual_32(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        == ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn char_traits_eq_16(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_lt_17(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_length_188(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_99(
    mut to: *mut libc::c_char,
    mut from: *const libc::c_char,
    mut n: usize,
) -> *mut libc::c_char {
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < (n) {
            'for_body: {
                (*to.offset((i) as isize)) = *from.offset((i) as isize);
            }
            i.prefix_inc();
        }
    }
    return to;
}
pub unsafe fn char_traits_eof_100() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_to_int_type_98(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_102(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_eq_int_type_101(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<()> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_locale_facet {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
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
impl Constructor<()> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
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
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    __empty: EmptyObject,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!("std_basic_iostream_char__std_char_traits_char__::destroy is never defined")
    }
}
impl MoveAssignable for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_char__std_char_traits_char__::move_assign is never defined"
        )
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_3);
    std::cell::LazyCell::force(&*&raw const npos_11);
    std::cell::LazyCell::force(&*&raw const none_21);
    std::cell::LazyCell::force(&*&raw const ctype_22);
    std::cell::LazyCell::force(&*&raw const numeric_23);
    std::cell::LazyCell::force(&*&raw const collate_24);
    std::cell::LazyCell::force(&*&raw const time_25);
    std::cell::LazyCell::force(&*&raw const monetary_26);
    std::cell::LazyCell::force(&*&raw const messages_27);
    std::cell::LazyCell::force(&*&raw const all_28);
    std::cell::LazyCell::force(&*&raw const boolalpha_64);
    std::cell::LazyCell::force(&*&raw const dec_65);
    std::cell::LazyCell::force(&*&raw const fixed_66);
    std::cell::LazyCell::force(&*&raw const hex_67);
    std::cell::LazyCell::force(&*&raw const internal_68);
    std::cell::LazyCell::force(&*&raw const left_69);
    std::cell::LazyCell::force(&*&raw const oct_70);
    std::cell::LazyCell::force(&*&raw const right_71);
    std::cell::LazyCell::force(&*&raw const scientific_72);
    std::cell::LazyCell::force(&*&raw const showbase_73);
    std::cell::LazyCell::force(&*&raw const showpoint_74);
    std::cell::LazyCell::force(&*&raw const showpos_75);
    std::cell::LazyCell::force(&*&raw const skipws_76);
    std::cell::LazyCell::force(&*&raw const unitbuf_77);
    std::cell::LazyCell::force(&*&raw const uppercase_78);
    std::cell::LazyCell::force(&*&raw const adjustfield_79);
    std::cell::LazyCell::force(&*&raw const basefield_80);
    std::cell::LazyCell::force(&*&raw const floatfield_81);
    std::cell::LazyCell::force(&*&raw const badbit_82);
    std::cell::LazyCell::force(&*&raw const eofbit_83);
    std::cell::LazyCell::force(&*&raw const failbit_84);
    std::cell::LazyCell::force(&*&raw const goodbit_85);
    std::cell::LazyCell::force(&*&raw const app_86);
    std::cell::LazyCell::force(&*&raw const ate_87);
    std::cell::LazyCell::force(&*&raw const binary_88);
    std::cell::LazyCell::force(&*&raw const in_89);
    std::cell::LazyCell::force(&*&raw const out_90);
    std::cell::LazyCell::force(&*&raw const trunc_91);
    std::cell::LazyCell::force(&*&raw const __noreplace_92);
    std::cell::LazyCell::force(&*&raw const beg_93);
    std::cell::LazyCell::force(&*&raw const cur_94);
    std::cell::LazyCell::force(&*&raw const end_95);
    std::cell::LazyCell::force(&*&raw const upper_103);
    std::cell::LazyCell::force(&*&raw const lower_104);
    std::cell::LazyCell::force(&*&raw const alpha_105);
    std::cell::LazyCell::force(&*&raw const digit_106);
    std::cell::LazyCell::force(&*&raw const xdigit_107);
    std::cell::LazyCell::force(&*&raw const space_108);
    std::cell::LazyCell::force(&*&raw const print_109);
    std::cell::LazyCell::force(&*&raw const graph_110);
    std::cell::LazyCell::force(&*&raw const cntrl_111);
    std::cell::LazyCell::force(&*&raw const punct_112);
    std::cell::LazyCell::force(&*&raw const alnum_113);
    std::cell::LazyCell::force(&*&raw const blank_114);
    std::cell::LazyCell::force(&*&raw const table_size_115);
    std::cell::LazyCell::force(&*&raw const id_39);
    std::cell::LazyCell::force(&*&raw const id_43);
    std::cell::LazyCell::force(&*&raw const id_41);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_128);
    std::cell::LazyCell::force(&*&raw const cout_130);
    std::cell::LazyCell::force(&*&raw const icase_134);
    std::cell::LazyCell::force(&*&raw const nosubs_135);
    std::cell::LazyCell::force(&*&raw const collate_136);
    std::cell::LazyCell::force(&*&raw const ECMAScript_137);
    std::cell::LazyCell::force(&*&raw const basic_138);
    std::cell::LazyCell::force(&*&raw const extended_139);
    std::cell::LazyCell::force(&*&raw const awk_140);
    std::cell::LazyCell::force(&*&raw const grep_141);
    std::cell::LazyCell::force(&*&raw const egrep_142);
    std::cell::LazyCell::force(&*&raw const __multiline_143);
    std::cell::LazyCell::force(&*&raw const __polynomial_144);
    std::cell::LazyCell::force(&*&raw const match_default_147);
    std::cell::LazyCell::force(&*&raw const match_not_bol_148);
    std::cell::LazyCell::force(&*&raw const match_not_eol_149);
    std::cell::LazyCell::force(&*&raw const match_not_bow_150);
    std::cell::LazyCell::force(&*&raw const match_not_eow_151);
    std::cell::LazyCell::force(&*&raw const match_not_null_152);
    std::cell::LazyCell::force(&*&raw const match_continuous_153);
    std::cell::LazyCell::force(&*&raw const match_prev_avail_154);
    std::cell::LazyCell::force(&*&raw const format_default_155);
    std::cell::LazyCell::force(&*&raw const error_collate_161);
    std::cell::LazyCell::force(&*&raw const error_ctype_162);
    std::cell::LazyCell::force(&*&raw const error_escape_163);
    std::cell::LazyCell::force(&*&raw const error_backref_164);
    std::cell::LazyCell::force(&*&raw const error_brack_165);
    std::cell::LazyCell::force(&*&raw const error_paren_166);
    std::cell::LazyCell::force(&*&raw const error_brace_167);
    std::cell::LazyCell::force(&*&raw const error_badbrace_168);
    std::cell::LazyCell::force(&*&raw const error_range_169);
    std::cell::LazyCell::force(&*&raw const error_space_170);
    std::cell::LazyCell::force(&*&raw const error_badrepeat_171);
    std::cell::LazyCell::force(&*&raw const error_complexity_172);
    std::cell::LazyCell::force(&*&raw const error_stack_173);
    std::cell::LazyCell::force(&*&raw const upper_175);
    std::cell::LazyCell::force(&*&raw const lower_176);
    std::cell::LazyCell::force(&*&raw const alpha_177);
    std::cell::LazyCell::force(&*&raw const digit_178);
    std::cell::LazyCell::force(&*&raw const xdigit_179);
    std::cell::LazyCell::force(&*&raw const space_180);
    std::cell::LazyCell::force(&*&raw const print_181);
    std::cell::LazyCell::force(&*&raw const graph_182);
    std::cell::LazyCell::force(&*&raw const cntrl_183);
    std::cell::LazyCell::force(&*&raw const punct_184);
    std::cell::LazyCell::force(&*&raw const alnum_185);
    std::cell::LazyCell::force(&*&raw const blank_186);
    std::cell::LazyCell::force(&*&raw const underscore_187);
}
