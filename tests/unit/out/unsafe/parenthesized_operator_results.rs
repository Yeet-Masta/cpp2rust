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
    pub unsafe fn to_i64(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_fpos___mbstate_t_;
        return (*this).offset_;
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
pub unsafe fn __cpp2rust_copied_3(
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
pub unsafe fn __cpp2rust_same_allocator_4(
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
pub unsafe fn __cpp2rust_takes_memory_5(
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
pub unsafe fn __cpp2rust_move_allocator_6(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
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
pub static mut npos_8: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_9(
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
pub type anon_10 = usize;
pub const anon_10___local: anon_10 = 3;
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
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_6, __cpp2rust_copied_3 ( &raw mut __tmp_6 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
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
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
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
        return if ((*this).capacity_) > (anon_10___local as usize) {
            (*this).capacity_
        } else {
            anon_10___local as usize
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
                __cpp2rust_takes_memory_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
                    __cpp2rust_move_allocator_6(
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
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(__object) , pos , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind({
            temporary!(__tmp_8: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_7: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            (  { let __object = this ; temporary!(__tmp_7, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(&raw mut __tmp_7, n , c , LvalueRef::bind(temporary!(__tmp_8 = CxxAllocator::zero_init() ) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(__object) , pos , LvalueRef ::bind ( & mut __tmp_7 ) , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        });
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
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_9 = 0_i32);
                char_traits_eq_11(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_9),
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
            __cpp2rust_same_allocator_4(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
        ))) && ((n) > (anon_10___local as usize))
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
    pub unsafe fn insert_87_wchar_t_ptr_0(
        this: LvalueRef<Self>,
        mut position: *mut i32,
        mut c: i32,
    ) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut pos : usize =   ( ( ( position as usize ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as usize   ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
            LvalueRef::bind(this),
            pos,
            1_usize,
            c,
        );
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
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
pub unsafe fn __cpp2rust_locale_lock_13() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_14)));
}
pub static mut none_15: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_16: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_20: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_21: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_22: std::cell::LazyCell<i32> =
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
                (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_23)).prefix_inc();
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
        let global: *const std_locale = (__cpp2rust_global_locale_24()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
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
            temporary!(__tmp_10: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_10,
                    std_locale::constructor_3(&raw mut __tmp_10, name)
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
pub unsafe fn __cpp2rust_is_classic_25(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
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
            && (basic_string_operator_EqualEqual_26(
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
                (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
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
                    (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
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
                (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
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
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                        ) {
                            (__tmp_11, __tmp_12) => {
                                (*__tmp_12) = (*__tmp_11).clone();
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
                        let mut __tmp_13 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_27))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_13, libc::strlen(__tmp_13)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_28))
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
                temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_14 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_14),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_15 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_15),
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
                                temporary!(
                                    __tmp_17,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_17).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_17,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_29,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_17).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_16, __tmp_18) => {
                                    (*__tmp_18) = std::mem::replace(&mut (*__tmp_16), vec![0]);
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
                            temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_19 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_20 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_29,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_20,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_20).add(i) != 0)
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
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_21, __tmp_23) => {
                                        (*__tmp_23) = std::mem::replace(&mut (*__tmp_21), vec![0]);
                                    }
                                }
                            };
                        }
                    }
                    i.prefix_inc();
                }
            }
            match (
                &mut *((*impl_).names).element(0_usize) as *const Vec<libc::c_char>,
                &mut *((*impl_).names).element(6_usize) as *mut Vec<libc::c_char>,
            ) {
                (__tmp_24, __tmp_25) => {
                    (*__tmp_25) = (*__tmp_24).clone();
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
                if __cpp2rust_is_classic_25(LvalueRef::bind(it)) {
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
                    temporary!(__tmp_26: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_26,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_26,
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
        std::cell::LazyCell::force(&*&raw const classic_30);
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_30)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_24() -> LvalueRef<std_locale> {
    std::cell::LazyCell::force(&*&raw const global_31);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_31)),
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
        let global: *mut std_locale = (__cpp2rust_global_locale_24()).as_ptr() as *mut std_locale;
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
                    (__cpp2rust_locale_lock_13()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_27: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_27,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_27,)
            )) != {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        } {
            {
                temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_28,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_28,)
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
        if __cpp2rust_is_classic_25(LvalueRef::bind(name)) {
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
pub struct std___cpp2rust_standard_facet_std_ctype_wchar_t__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_ctype_wchar_t__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_ctype_wchar_t_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 1 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_25(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_ctype_wchar_t_ =
                    Box::leak(Box::new(<std_ctype_wchar_t_>::zero_init()));
                std_ctype_wchar_t_::constructor_1(__p, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_ctype_byname_wchar_t_ =
                    Box::leak(Box::new(<std_ctype_byname_wchar_t_>::zero_init()));
                std_ctype_byname_wchar_t_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_ctype_wchar_t_;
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
        if __cpp2rust_is_classic_25(LvalueRef::bind(name)) {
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
pub struct std___cpp2rust_standard_facet_std_numpunct_wchar_t__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_numpunct_wchar_t__ {
    pub unsafe fn make(loc: LvalueRef<Const<std_locale>>) -> *const std_numpunct_wchar_t_ {
        let loc = loc.as_ptr() as *const std_locale;
        let name: *const Vec<libc::c_char> =
            (std_locale::__name_of(LvalueRef::bind(&raw const (*loc)), 2 as i32)).as_ptr()
                as *const Vec<libc::c_char>;
        if __cpp2rust_is_classic_25(LvalueRef::bind(name)) {
            return ({
                let __p: *mut std_numpunct_wchar_t_ =
                    Box::leak(Box::new(<std_numpunct_wchar_t_>::zero_init()));
                std_numpunct_wchar_t_::constructor_1(__p, 0_usize);
                __p
            })
            .cast_const();
        }
        return base_ptr!(
            {
                let __p: *mut std_numpunct_byname_wchar_t_ =
                    Box::leak(Box::new(<std_numpunct_byname_wchar_t_>::zero_init()));
                std_numpunct_byname_wchar_t_::constructor_2(__p, LvalueRef::bind(name), 0_usize);
                __p
            },
            __base
        ) as *const std_numpunct_wchar_t_;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_standard_facet_std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  = Box::leak(Box::new(<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ >::zero_init())); std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
pub unsafe fn __cpp2rust_find_facet_32(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_33))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_33))),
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
pub unsafe fn __cpp2rust_find_facet_34(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_35))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_35))),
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
pub unsafe fn __cpp2rust_find_facet_36(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_37))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_37))),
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
pub unsafe fn __cpp2rust_find_facet_38(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_wchar_t_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_39))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_ctype_wchar_t__::make(LvalueRef::bind(loc),),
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
            __f(__p, ::std::any::TypeId::of::<std_ctype_wchar_t_>()) as *const std_ctype_wchar_t_
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_40(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_41))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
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
            __f(__p, ::std::any::TypeId::of::<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>()) as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___
        }
    };
}
pub unsafe fn __cpp2rust_find_facet_42(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_wchar_t_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_43))),
    );
    if (found).is_null() {
        found = base_ptr!(
            std___cpp2rust_standard_facet_std_numpunct_wchar_t__::make(LvalueRef::bind(loc),),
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
            __f(__p, ::std::any::TypeId::of::<std_numpunct_wchar_t_>())
                as *const std_numpunct_wchar_t_
        }
    };
}
pub unsafe fn use_facet_44(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_32(LvalueRef::bind(loc));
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
        __cpp2rust_find_facet_34(LvalueRef::bind(loc));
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
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_36(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_47(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_ctype_wchar_t_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_wchar_t_ = __cpp2rust_find_facet_38(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_48(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<
    Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found : *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ = __cpp2rust_find_facet_40 ( LvalueRef ::bind ( loc ) , ) ;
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
pub unsafe fn use_facet_49(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_wchar_t_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_wchar_t_ = __cpp2rust_find_facet_42(LvalueRef::bind(loc));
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
static mut locked_14: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_23: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_27: std::cell::LazyCell<[*const libc::c_char; 12]> =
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
static mut order_28: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_29: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut classic_30: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_30),
            ))
        });
        __static
    }
});
static mut global_31: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_31),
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
            LvalueRef::bind((generic_category_50()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_50()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_29: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_29 = make_error_code_51(e,)))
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
            LvalueRef::bind((system_category_52()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_52()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_53(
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
            temporary!(__tmp_30: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_30 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_53(LvalueRef::bind(&mut __tmp_30), LvalueRef::bind(condition))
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
            let mut __tmp_31 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_31,
                (0..).take_while(|&i| *(__tmp_31).add(i) != 0).count() + 1,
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
            let mut __tmp_32 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_32,
                (0..).take_while(|&i| *(__tmp_32).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_50()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_50() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_54);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_54)).__base);
}
pub unsafe fn system_category_52() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_55);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_55)).__base);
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
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_33,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_33,)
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
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_34 = {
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
                                __tmp_35,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_35,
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
            temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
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
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_37 = std::slice::from_raw_parts(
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
static mut category_54: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_54),
                ))
            });
            __static
        }
    });
static mut category_55: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_55),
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
pub unsafe fn operator_bitand_56(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_57(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_58(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_59(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_57(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_39, __tmp_38) => {
                __tmp_38.write(__tmp_39);
                __tmp_38
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_60(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_56(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_41, __tmp_40) => {
                __tmp_40.write(__tmp_41);
                __tmp_40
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
pub unsafe fn operator_bitand_61(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_62(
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
pub unsafe fn operator_bitand_63(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_64(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_65(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_64(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_43, __tmp_42) => {
                __tmp_42.write(__tmp_43);
                __tmp_42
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
            let mut __tmp_44 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_44,
                (0..).take_while(|&i| *(__tmp_44).add(i) != 0).count() + 1,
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
pub unsafe fn iostream_category_66() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_67);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_67)).__base);
}
pub unsafe fn make_error_code_51(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_66()).as_ptr() as *const std_error_category),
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
pub static mut boolalpha_68: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_69: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_70: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_71: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_72: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_73: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_74: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_75: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_76: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_77: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_78: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_79: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_80: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_81: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_82: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_83: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_57(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_57(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_84: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_57(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_57(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_85: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_57(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_86: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_87: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_88: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_89: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_90: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_91: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_92: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_93: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_94: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_95: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_96: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_97: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_98: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_99: std::cell::LazyCell<std__Ios_Seekdir> =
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
            operator_bitor_assign_59(LvalueRef::bind(_a), flags)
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
                operator_bitand_56(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_58(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_56(_a, mask)
            };
            operator_bitor_57(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_60(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_58(_a)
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
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_100);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_100)) = sync;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_101)).postfix_inc();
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
            operator_bitor_57(_a, 2 as std__Ios_Fmtflags)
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
                operator_bitor_assign_65(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_63(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_45: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_45,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_45,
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
static mut category_67: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_67),
                ))
            });
            __static
        }
    });
static mut synced_100: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_101: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_102(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_102(LvalueRef::bind(&c)) as i32,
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
    unsafe fn eback(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).eback_;
    }
    unsafe fn gptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).gptr_;
    }
    unsafe fn egptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).egptr_;
    }
    unsafe fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).gptr_ = ((*this).gptr_).wrapping_add(n as usize);
    }
    unsafe fn setg(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut next: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).eback_ = begin;
        (*this).gptr_ = next;
        (*this).egptr_ = end;
    }
    unsafe fn pbase(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pbase_;
    }
    unsafe fn pptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).pptr_;
    }
    unsafe fn epptr(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_basic_streambuf_char__std_char_traits_char__;
        return (*this).epptr_;
    }
    unsafe fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pptr_ = ((*this).pptr_).wrapping_add(n as usize);
    }
    unsafe fn setp(
        this: LvalueRef<Self>,
        mut begin: *mut libc::c_char,
        mut end: *mut libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        (*this).pbase_ = begin;
        (*this).pptr_ = begin;
        (*this).epptr_ = end;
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
                char_traits_copy_103(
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
                temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_46 = char_traits_eof_104() as i32);
                    char_traits_eq_int_type_105(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_46))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_106(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_104() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_47 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_48 = char_traits_eof_104() as i32);
                char_traits_eq_int_type_105(
                    LvalueRef::bind(&mut __tmp_47),
                    LvalueRef::bind(&mut __tmp_48),
                )
            }
        } {
            return char_traits_eof_104() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_102(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_104() as i32;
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
                char_traits_copy_103(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_49 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_102(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_50 = char_traits_eof_104() as i32);
                    char_traits_eq_int_type_105(
                        LvalueRef::bind(&mut __tmp_49),
                        LvalueRef::bind(&mut __tmp_50),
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
        return char_traits_eof_104() as i32;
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
#[derive(TypeTraits, CppRecord, MoveAssignable)]
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub __vptr: VPtr<std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable>,
    eback_: *mut i32,
    gptr_: *mut i32,
    egptr_: *mut i32,
    pbase_: *mut i32,
    pptr_: *mut i32,
    epptr_: *mut i32,
    locale_: std_locale,
}
pub struct std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
        ::std::any::TypeId,
    ) -> *mut (),
    pub __delete: unsafe fn(*mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
    pub __destroy: unsafe fn(*mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
    pub imbue: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        LvalueRef<Const<std_locale>>,
    ),
    pub setbuf: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *mut i32,
        isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    pub seekoff: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        i64,
        std__Ios_Seekdir,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub seekpos: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        std_fpos___mbstate_t_,
        std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_,
    pub sync: unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> i32,
    pub showmanyc:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> isize,
    pub xsgetn: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *mut i32,
        isize,
    ) -> isize,
    pub underflow:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub uflow: unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>) -> u32,
    pub pbackfail:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
    pub xsputn: unsafe fn(
        LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        *const i32,
        isize,
    ) -> isize,
    pub overflow:
        unsafe fn(LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>, u32) -> u32,
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>(
                c"St15basic_streambufIwSt11char_traitsIwEE",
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
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            sync: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
        };
    pub unsafe fn imbue_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: LvalueRef<Const<std_locale>>,
    ) {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .imbue;
        __f(this, __a0)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *mut i32,
        __a1: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .setbuf;
        __f(this, __a0, __a1)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .seekoff;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .seekpos;
        __f(this, __a0, __a1)
    }
    pub unsafe fn sync_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .sync;
        __f(this)
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .showmanyc;
        __f(this)
    }
    pub unsafe fn xsgetn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *mut i32,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .xsgetn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .underflow;
        __f(this)
    }
    pub unsafe fn uflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .uflow;
        __f(this)
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .pbackfail;
        __f(this, __a0)
    }
    pub unsafe fn xsputn_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: *const i32,
        __a1: isize,
    ) -> isize {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .xsputn;
        __f(this, __a0, __a1)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
        __a0: u32,
    ) -> u32 {
        let __f = (*(this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__))
            .__vptr
            .get()
            .overflow;
        __f(this, __a0)
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__) {
        let __p = __p as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __p = __p as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn pubsync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync_virtual(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: i32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_107(LvalueRef::bind(&c)) as u32;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_107(LvalueRef::bind(&c)) as u32,
        );
    }
    pub unsafe fn sputn(this: LvalueRef<Self>, mut chars: *const i32, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn_virtual(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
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
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).eback_).write((*other).eback_);
        (&raw mut (*this).gptr_).write((*other).gptr_);
        (&raw mut (*this).egptr_).write((*other).egptr_);
        (&raw mut (*this).pbase_).write((*other).pbase_);
        (&raw mut (*this).pptr_).write((*other).pptr_);
        (&raw mut (*this).epptr_).write((*other).epptr_);
        std_locale::constructor_2(&raw mut (*this).locale_, LvalueRef::bind(&(*other).locale_));
    }
    unsafe fn eback(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).eback_;
    }
    unsafe fn gptr(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).gptr_;
    }
    unsafe fn egptr(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).egptr_;
    }
    unsafe fn gbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (*this).gptr_ = ((*this).gptr_).wrapping_add(n as usize);
    }
    unsafe fn setg(
        this: LvalueRef<Self>,
        mut begin: *mut i32,
        mut next: *mut i32,
        mut end: *mut i32,
    ) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (*this).eback_ = begin;
        (*this).gptr_ = next;
        (*this).egptr_ = end;
    }
    unsafe fn pbase(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).pbase_;
    }
    unsafe fn pptr(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).pptr_;
    }
    unsafe fn epptr(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return (*this).epptr_;
    }
    unsafe fn pbump(this: LvalueRef<Self>, mut n: i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (*this).pptr_ = ((*this).pptr_).wrapping_add(n as usize);
    }
    unsafe fn setp(this: LvalueRef<Self>, mut begin: *mut i32, mut end: *mut i32) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (*this).pbase_ = begin;
        (*this).pptr_ = begin;
        (*this).epptr_ = end;
    }
    unsafe fn imbue(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_locale>>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let _a0 = _a0.as_ptr() as *const std_locale;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut _a0: *mut i32,
        mut _a1: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return this;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut _a0: i64,
        mut _a1: std__Ios_Seekdir,
        mut _a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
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
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
            __v
        };
    }
    unsafe fn sync(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return 0;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return 0_isize;
    }
    unsafe fn xsgetn(this: LvalueRef<Self>, mut chars: *mut i32, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let mut read: isize = 0_isize;
        'loop_: while (read) < (n) {
            let mut available: isize = (((*this).egptr_ as usize)
                .wrapping_sub((*this).gptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (read)) {
                    available
                } else {
                    (n) - (read)
                };
                char_traits_copy_108(
                    chars.offset((read) as isize),
                    ((*this).gptr_).cast_const(),
                    count as usize,
                );
                (*this).gptr_ = ((*this).gptr_).wrapping_add(count as usize);
                read += count;
                continue 'loop_;
            }
            let mut c: u32 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
                LvalueRef::bind(this),
            );
            if {
                temporary!(__tmp_51: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_51 = char_traits_eof_109() as u32);
                    char_traits_eq_int_type_110(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_51))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_111(LvalueRef::bind(&c)) as i32;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_109() as u32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if {
            temporary!(__tmp_52: u32 = ZeroInitialization::zero_init());
            temporary!(__tmp_53: u32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_52 =
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                            LvalueRef::bind(this),
                        )
                );
                temporary!(__tmp_53 = char_traits_eof_109() as u32);
                char_traits_eq_int_type_110(
                    LvalueRef::bind(&mut __tmp_52),
                    LvalueRef::bind(&mut __tmp_53),
                )
            }
        } {
            return char_traits_eof_109() as u32;
        }
        let mut c: u32 = char_traits_to_int_type_107(LvalueRef::bind(&(*(*this).gptr_))) as u32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_109() as u32;
    }
    unsafe fn xsputn(this: LvalueRef<Self>, mut chars: *const i32, mut n: isize) -> isize {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let mut written: isize = 0_isize;
        'loop_: while (written) < (n) {
            let mut available: isize = (((*this).epptr_ as usize)
                .wrapping_sub((*this).pptr_ as usize)
                .cast_signed()
                / ::std::mem::size_of::<i32>().cast_signed())
                as i64 as isize;
            if (available) > (0_isize) {
                let mut count: isize = if (available) < ((n) - (written)) {
                    available
                } else {
                    (n) - (written)
                };
                char_traits_copy_108(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_54: u32 = ZeroInitialization::zero_init());
                temporary!(__tmp_55: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_54 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual ( LvalueRef::bind(this ) ,   char_traits_to_int_type_107 ( LvalueRef ::bind ( & ( * chars . offset ( ( written ) as isize ) ) ) , ) as u32   , ) );
                    temporary!(__tmp_55 = char_traits_eof_109() as u32);
                    char_traits_eq_int_type_110(
                        LvalueRef::bind(&mut __tmp_54),
                        LvalueRef::bind(&mut __tmp_55),
                    )
                }
            } {
                break;
            }
            written.prefix_inc();
        }
        return written;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_109() as u32;
    }
}
impl Destructible for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl CopyAssignable for std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_streambuf_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *const std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    failed_: bool,
}
impl std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).buffer_).write(
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*stream).__vbase_ptr),
            )),
        );
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        if (!((*this).failed_))
            && ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sputc(
                LvalueRef::bind(&raw mut (*(*this).buffer_)),
                value,
            )) == (-1_i32 as u32))
        {
            (*this).failed_ = true;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn failed(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return (*this).failed_;
    }
}
impl IteratorTraits for std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub static mut upper_112: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_113: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_114: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_115: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_116: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_117: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_118: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_119: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_120: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_121: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_122: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_123: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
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
pub static mut table_size_124: std::cell::LazyCell<usize> =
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
        std::cell::LazyCell::force(&*&raw const table_125);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_125))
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_wchar_t_ {
    pub __base_1: EmptyBase<std_ctype_base>,
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_ctype_wchar_t__VTable>,
    name_: Vec<libc::c_char>,
}
pub struct std_ctype_wchar_t__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_ctype_wchar_t_, ::std::any::TypeId) -> *mut (),
    pub do_is_16: unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, i32) -> bool,
    pub do_is_17: unsafe fn(
        LvalueRef<Const<std_ctype_wchar_t_>>,
        *const i32,
        *const i32,
        *mut u16,
    ) -> *const i32,
    pub do_scan_is:
        unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, *const i32, *const i32) -> *const i32,
    pub do_scan_not:
        unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, u16, *const i32, *const i32) -> *const i32,
    pub do_toupper_20: unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32) -> i32,
    pub do_toupper_21:
        unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, *mut i32, *const i32) -> *const i32,
    pub do_tolower_22: unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32) -> i32,
    pub do_tolower_23:
        unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, *mut i32, *const i32) -> *const i32,
    pub do_widen_24: unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, libc::c_char) -> i32,
    pub do_widen_25: unsafe fn(
        LvalueRef<Const<std_ctype_wchar_t_>>,
        *const libc::c_char,
        *const libc::c_char,
        *mut i32,
    ) -> *const libc::c_char,
    pub do_narrow_26:
        unsafe fn(LvalueRef<Const<std_ctype_wchar_t_>>, i32, libc::c_char) -> libc::c_char,
    pub do_narrow_27: unsafe fn(
        LvalueRef<Const<std_ctype_wchar_t_>>,
        *const i32,
        *const i32,
        libc::c_char,
        *mut libc::c_char,
    ) -> *const i32,
}
impl std_ctype_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_wchar_t_>(c"St5ctypeIwE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_wchar_t_, __base) as *mut std_ctype_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_wchar_t_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_wchar_t_, __base) as *mut std_ctype_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_wchar_t_, __base) as *mut std_ctype_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_wchar_t__VTable = std_ctype_wchar_t__VTable {
        __type: TypeInfo::of::<std_ctype_wchar_t_>(c"St5ctypeIwE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_is_16: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_is_16(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_is_17: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_is_17(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_scan_is: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_scan_is(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_scan_not: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_scan_not(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_toupper_20: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_toupper_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_toupper_21: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_toupper_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_tolower_22: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_tolower_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_tolower_23: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_tolower_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_widen_24: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_widen_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_widen_25: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_widen_25(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_26: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_narrow_26(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_narrow_27: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_wchar_t_::do_narrow_27(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
    pub unsafe fn do_is_16_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_is_16;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_is_17_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: *const i32,
        __a1: *const i32,
        __a2: *mut u16,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_is_17;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_scan_is_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: *const i32,
        __a2: *const i32,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_scan_is;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_scan_not_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: u16,
        __a1: *const i32,
        __a2: *const i32,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_scan_not;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_toupper_20_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_toupper_20;
        __f(this, __a0)
    }
    pub unsafe fn do_toupper_21_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: *mut i32,
        __a1: *const i32,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_toupper_21;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_tolower_22_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: i32,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_tolower_22;
        __f(this, __a0)
    }
    pub unsafe fn do_tolower_23_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: *mut i32,
        __a1: *const i32,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_tolower_23;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_widen_24_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: libc::c_char,
    ) -> i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_widen_24;
        __f(this, __a0)
    }
    pub unsafe fn do_widen_25_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: *const libc::c_char,
        __a1: *const libc::c_char,
        __a2: *mut i32,
    ) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_widen_25;
        __f(this, __a0, __a1, __a2)
    }
    pub unsafe fn do_narrow_26_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: i32,
        __a1: libc::c_char,
    ) -> libc::c_char {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_narrow_26;
        __f(this, __a0, __a1)
    }
    pub unsafe fn do_narrow_27_virtual(
        this: LvalueRef<Const<std_ctype_wchar_t_>>,
        __a0: *const i32,
        __a1: *const i32,
        __a2: libc::c_char,
        __a3: *mut libc::c_char,
    ) -> *const i32 {
        let __f = (*(this.as_ptr() as *const std_ctype_wchar_t_))
            .__vptr
            .get()
            .do_narrow_27;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_ctype_wchar_t_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_wchar_t_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_wchar_t_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_wchar_t_>) {
        let __p = this.as_ptr() as *mut std_ctype_wchar_t_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        (&raw mut (*this).name_).write(
            std::slice::from_raw_parts(
                c"C".as_ptr(),
                (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn is_2(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i32) -> bool {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_is_16_virtual(LvalueRef::bind(this), kinds, c);
    }
    pub unsafe fn is_3(
        this: LvalueRef<Const<Self>>,
        mut begin: *const i32,
        mut end: *const i32,
        mut kinds: *mut u16,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_is_17_virtual(LvalueRef::bind(this), begin, end, kinds);
    }
    pub unsafe fn scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_scan_is_virtual(LvalueRef::bind(this), kinds, begin, end);
    }
    pub unsafe fn scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_scan_not_virtual(LvalueRef::bind(this), kinds, begin, end);
    }
    pub unsafe fn toupper_6(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_toupper_20_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn toupper_7(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_toupper_21_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn tolower_8(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_tolower_22_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn tolower_9(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_tolower_23_virtual(LvalueRef::bind(this), begin, end);
    }
    pub unsafe fn widen_10(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_widen_24_virtual(LvalueRef::bind(this), c);
    }
    pub unsafe fn widen_11(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut i32,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_widen_25_virtual(LvalueRef::bind(this), begin, end, to);
    }
    pub unsafe fn narrow_12(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        mut other: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_narrow_26_virtual(LvalueRef::bind(this), c, other);
    }
    pub unsafe fn narrow_13(
        this: LvalueRef<Const<Self>>,
        mut begin: *const i32,
        mut end: *const i32,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        return std_ctype_wchar_t_::do_narrow_27_virtual(
            LvalueRef::bind(this),
            begin,
            end,
            other,
            to,
        );
    }
    unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        (&raw mut (*this).name_).write((*name).clone());
    }
    unsafe fn do_is_16(this: LvalueRef<Const<Self>>, mut kinds: u16, mut c: i32) -> bool {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        if (std_ctype_wchar_t_::__is_ascii(c))
            || (__cpp2rust_is_classic_25(LvalueRef::bind(&(*this).name_)))
        {
            return ((if std_ctype_wchar_t_::__is_ascii(c) {
                std_ctype_base::__classic_mask(c) as i32
            } else {
                0
            }) & (kinds as i32))
                != (0);
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return ((std_ctype_wchar_t_::__mask_of(c)) & (kinds as i32)) != (0);
    }
    unsafe fn do_is_17(
        this: LvalueRef<Const<Self>>,
        mut begin: *const i32,
        mut end: *const i32,
        mut kinds: *mut u16,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while (begin) != (end) {
            'for_body: {
                let mut found: i32 = 0;
                {
                    let mut __begin3: *const u16 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut all_126)).as_ptr();
                    let mut __end3: *const u16 =
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut all_126))
                            .as_ptr()
                            .offset((10_i64) as isize);
                    'loop_: for _ in Iterator::new(
                        (&mut __begin3).bind_lvalue(),
                        (&mut __end3).bind_lvalue_const(),
                    ) {
                        let mut it: u16 = *__begin3;
                        found |= if std_ctype_wchar_t_::do_is_16_virtual(
                            LvalueRef::bind(this),
                            it,
                            *begin,
                        ) {
                            it as i32
                        } else {
                            0
                        };
                    }
                }
                (*kinds) = found as u16;
                kinds.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_scan_is(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while ((begin) != (end))
            && (!(std_ctype_wchar_t_::do_is_16_virtual(LvalueRef::bind(this), kinds, *begin)))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    unsafe fn do_scan_not(
        this: LvalueRef<Const<Self>>,
        mut kinds: u16,
        mut begin: *const i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while ((begin) != (end))
            && (std_ctype_wchar_t_::do_is_16_virtual(LvalueRef::bind(this), kinds, *begin))
        {
            begin.prefix_inc();
        }
        return begin;
    }
    unsafe fn do_toupper_20(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        if (std_ctype_wchar_t_::__is_ascii(c))
            || (__cpp2rust_is_classic_25(LvalueRef::bind(&(*this).name_)))
        {
            return if ((c) >= (97 as i32)) && ((c) <= (122 as i32)) {
                ((c) - (97 as i32)) + (65 as i32)
            } else {
                c
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::ctype::towupper(c as u32)) as i32;
    }
    unsafe fn do_toupper_21(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_wchar_t_::do_toupper_20_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_tolower_22(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        if (std_ctype_wchar_t_::__is_ascii(c))
            || (__cpp2rust_is_classic_25(LvalueRef::bind(&(*this).name_)))
        {
            return if ((c) >= (65 as i32)) && ((c) <= (90 as i32)) {
                ((c) - (65 as i32)) + (97 as i32)
            } else {
                c
            };
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::ctype::towlower(c as u32)) as i32;
    }
    unsafe fn do_tolower_23(
        this: LvalueRef<Const<Self>>,
        mut begin: *mut i32,
        mut end: *const i32,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while ((begin).cast_const()) != (end) {
            'for_body: {
                (*begin) = std_ctype_wchar_t_::do_tolower_22_virtual(LvalueRef::bind(this), *begin);
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_widen_24(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        let mut byte: u8 = c as u8;
        if (byte as i32) < (128) {
            return byte as i32;
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        return (libcc2rs::c_api::btowc(byte as i32)) as i32;
    }
    unsafe fn do_widen_25(
        this: LvalueRef<Const<Self>>,
        mut begin: *const libc::c_char,
        mut end: *const libc::c_char,
        mut to: *mut i32,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) = std_ctype_wchar_t_::do_widen_24_virtual(LvalueRef::bind(this), *begin);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn do_narrow_26(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        mut other: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        if std_ctype_wchar_t_::__is_ascii(c) {
            return c as libc::c_char;
        }
        object!(
            guard,
            std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(&(*this).name_))
        );
        let mut byte: i32 = libcc2rs::c_api::wctob(c as u32);
        return if (byte) == (-1_i32) {
            other
        } else {
            byte as libc::c_char
        };
    }
    unsafe fn do_narrow_27(
        this: LvalueRef<Const<Self>>,
        mut begin: *const i32,
        mut end: *const i32,
        mut other: libc::c_char,
        mut to: *mut libc::c_char,
    ) -> *const i32 {
        let this = this.as_ptr() as *const std_ctype_wchar_t_;
        'loop_: while (begin) != (end) {
            'for_body: {
                (*to) =
                    std_ctype_wchar_t_::do_narrow_26_virtual(LvalueRef::bind(this), *begin, other);
                to.prefix_inc();
            }
            begin.prefix_inc();
        }
        return end;
    }
    unsafe fn __is_ascii(mut c: i32) -> bool {
        return ((c) >= (0)) && ((c) < (128));
    }
    unsafe fn __mask_of(mut wide: i32) -> i32 {
        let mut c: u32 = wide as u32;
        let mut mask: i32 = 0;
        mask |= if libcc2rs::ctype::iswupper(c) != 0 {
            (256 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswlower(c) != 0 {
            (512 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswalpha(c) != 0 {
            (1024 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswdigit(c) != 0 {
            (2048 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswxdigit(c) != 0 {
            (4096 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswspace(c) != 0 {
            (8192 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswprint(c) != 0 {
            (16384 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswcntrl(c) != 0 {
            (2 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswpunct(c) != 0 {
            (4 as u16) as i32
        } else {
            0
        };
        mask |= if libcc2rs::ctype::iswblank(c) != 0 {
            (1 as u16) as i32
        } else {
            0
        };
        return mask;
    }
}
impl Destructible for std_ctype_wchar_t_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_wchar_t_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_ctype_wchar_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub static mut id_33: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (1 as i32) });
        __v
    }
});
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
            temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_56 = std::slice::from_raw_parts(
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
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_25(LvalueRef::bind(name)));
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
            let mut __tmp_57 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_57)) {
                ((__tmp_57) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_57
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_ctype_byname_wchar_t_ {
    pub __base: std_ctype_wchar_t_,
}
impl std_ctype_byname_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_ctype_byname_wchar_t_>(c"St12ctype_bynameIwE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_wchar_t_, __base.__base)
                as *mut std_ctype_byname_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_wchar_t_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_wchar_t_>() {
                return (base_ptr!(__p, __base) as *mut std_ctype_wchar_t_).cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_base>() {
                return (base_ptr!(__p, __base.__base_1) as *mut std_ctype_base).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_wchar_t_, __base.__base)
                as *mut std_ctype_byname_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_wchar_t_, __base.__base)
                as *mut std_ctype_byname_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_ctype_wchar_t__VTable = std_ctype_wchar_t__VTable {
        __type: TypeInfo::of::<std_ctype_byname_wchar_t_>(c"St12ctype_bynameIwE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_ctype_byname_wchar_t_, __base)
                as *mut std_ctype_byname_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_ctype_byname_wchar_t_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_is_16: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_is_16(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_is_17: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_is_17(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_scan_is: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_scan_is(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_scan_not: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_scan_not(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_toupper_20: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_toupper_20(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_toupper_21: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_toupper_21(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_tolower_22: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_tolower_22(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_tolower_23: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_tolower_23(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_widen_24: |__this, __a0| unsafe {
            std_ctype_wchar_t_::do_widen_24(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
            )
        },
        do_widen_25: |__this, __a0, __a1, __a2| unsafe {
            std_ctype_wchar_t_::do_widen_25(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
            )
        },
        do_narrow_26: |__this, __a0, __a1| unsafe {
            std_ctype_wchar_t_::do_narrow_26(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
            )
        },
        do_narrow_27: |__this, __a0, __a1, __a2, __a3| unsafe {
            std_ctype_wchar_t_::do_narrow_27(
                LvalueRef::bind(__this.as_ptr() as *const std_ctype_wchar_t_),
                __a0,
                __a1,
                __a2,
                __a3,
            )
        },
    };
}
impl std_ctype_byname_wchar_t_ {
    unsafe fn delete_virtual(__p: *mut std_ctype_byname_wchar_t_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_ctype_byname_wchar_t_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_ctype_byname_wchar_t_>) {
        let __p = this.as_ptr() as *mut std_ctype_byname_wchar_t_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_ctype_byname_wchar_t_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_ctype_wchar_t_::constructor_2(
            &raw mut (*this).__base,
            LvalueRef::bind(name),
            references,
        );
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_1));
    }
}
impl Destructible for std_ctype_byname_wchar_t_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_ctype_byname_wchar_t_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_wchar_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_widen_127(
    __return: *mut Vec<libc::c_char>,
    mut text: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = vec![0];
    let _dtor_result = DestroyGuard::new(&raw mut result);
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            {
                let mut __tmp_58 = { (*text) as libc::c_char };
                (result).pop();
                (result).push(__tmp_58);
                (result).push(0)
            };
        }
        text.prefix_inc();
    }
    __return.write(std::mem::replace(&mut result, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_widen_128(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    mut text: *const libc::c_char,
) {
    let result: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
        __return
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        __return,
    );
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*result)),
                (*text) as i32,
            );
        }
        text.prefix_inc();
    }
    _returned_result.release();
    return;
}
pub unsafe fn __cpp2rust_from_locale_129(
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
pub unsafe fn __cpp2rust_from_locale_130(
    mut text: *const libc::c_char,
    result: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let result = result.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let mut size: usize = libcc2rs::c_api::mbstowcs(std::ptr::null_mut(), text, 0_usize);
    object!(chars, CxxVector<i32>, |chars| Constructor::construct(
        chars,
        (if (size) == (-1_i32 as usize) {
            1_usize
        } else {
            (size).wrapping_add(1_usize)
        },)
    ));
    if (size) != (-1_i32 as usize) {
        libcc2rs::c_api::mbstowcs((chars).data(), text, (chars).size());
    }
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::operator_assign_19(
        LvalueRef::bind(&raw mut (*result)),
        ((chars).data()).cast_const(),
    );
}
pub unsafe fn __cpp2rust_character_131(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_129(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_character_132(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> i32 {
    object!(
        chars,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    __cpp2rust_from_locale_130(text, LvalueRef::bind(&mut chars));
    return if (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
        LvalueRef::bind(&raw const chars),
    )) == (1_usize)
    {
        * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(&raw mut chars ) , 0_usize , ) ).as_ptr() as *mut i32 )
    } else {
        other as i32
    };
}
pub unsafe fn __cpp2rust_grouping_133(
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
pub static mut id_37: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        __cpp2rust_widen_127(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_127(__return, c"false".as_ptr());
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
pub static mut id_43: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_wchar_t_ {
    pub __base: std_locale_facet,
    pub __vptr: VPtr<std_numpunct_wchar_t__VTable>,
    point_: i32,
    separator_: i32,
    grouping_: Vec<libc::c_char>,
}
pub struct std_numpunct_wchar_t__VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_numpunct_wchar_t_, ::std::any::TypeId) -> *mut (),
    pub do_decimal_point: unsafe fn(LvalueRef<Const<std_numpunct_wchar_t_>>) -> i32,
    pub do_thousands_sep: unsafe fn(LvalueRef<Const<std_numpunct_wchar_t_>>) -> i32,
    pub do_grouping: unsafe fn(LvalueRef<Const<std_numpunct_wchar_t_>>, *mut Vec<libc::c_char>),
    pub do_truename: unsafe fn(
        LvalueRef<Const<std_numpunct_wchar_t_>>,
        *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ),
    pub do_falsename: unsafe fn(
        LvalueRef<Const<std_numpunct_wchar_t_>>,
        *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ),
}
impl std_numpunct_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_wchar_t_>(c"NSt7__cxx118numpunctIwEE"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_numpunct_wchar_t_, __base) as *mut std_numpunct_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_wchar_t_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_numpunct_wchar_t_, __base) as *mut std_numpunct_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_numpunct_wchar_t_, __base) as *mut std_numpunct_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_wchar_t__VTable = std_numpunct_wchar_t__VTable {
        __type: TypeInfo::of::<std_numpunct_wchar_t_>(c"NSt7__cxx118numpunctIwEE"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_wchar_t_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_wchar_t_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_wchar_t_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_wchar_t_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
    };
    pub unsafe fn do_decimal_point_virtual(this: LvalueRef<Const<std_numpunct_wchar_t_>>) -> i32 {
        let __f = (*(this.as_ptr() as *const std_numpunct_wchar_t_))
            .__vptr
            .get()
            .do_decimal_point;
        __f(this)
    }
    pub unsafe fn do_thousands_sep_virtual(this: LvalueRef<Const<std_numpunct_wchar_t_>>) -> i32 {
        let __f = (*(this.as_ptr() as *const std_numpunct_wchar_t_))
            .__vptr
            .get()
            .do_thousands_sep;
        __f(this)
    }
    pub unsafe fn do_grouping_virtual(
        this: LvalueRef<Const<std_numpunct_wchar_t_>>,
        __a0: *mut Vec<libc::c_char>,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_wchar_t_))
            .__vptr
            .get()
            .do_grouping;
        __f(this, __a0)
    }
    pub unsafe fn do_truename_virtual(
        this: LvalueRef<Const<std_numpunct_wchar_t_>>,
        __a0: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_wchar_t_))
            .__vptr
            .get()
            .do_truename;
        __f(this, __a0)
    }
    pub unsafe fn do_falsename_virtual(
        this: LvalueRef<Const<std_numpunct_wchar_t_>>,
        __a0: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let __f = (*(this.as_ptr() as *const std_numpunct_wchar_t_))
            .__vptr
            .get()
            .do_falsename;
        __f(this, __a0)
    }
}
impl std_numpunct_wchar_t_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_wchar_t_) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_wchar_t_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_wchar_t_>) {
        let __p = this.as_ptr() as *mut std_numpunct_wchar_t_;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_wchar_t_ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_wchar_t_::__VTABLE_1));
        (&raw mut (*this).point_).write(('.' as libc::c_char) as i32);
        (&raw mut (*this).separator_).write((',' as libc::c_char) as i32);
        (&raw mut (*this).grouping_).write(vec![0]);
    }
    pub unsafe fn decimal_point(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        return std_numpunct_wchar_t_::do_decimal_point_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn thousands_sep(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        return std_numpunct_wchar_t_::do_thousands_sep_virtual(LvalueRef::bind(this));
    }
    pub unsafe fn grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        std_numpunct_wchar_t_::do_grouping_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn truename(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        std_numpunct_wchar_t_::do_truename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn falsename(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        std_numpunct_wchar_t_::do_falsename_virtual(LvalueRef::bind(this), __return);
        return;
    }
    unsafe fn do_decimal_point(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        return (*this).point_;
    }
    unsafe fn do_thousands_sep(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        return (*this).separator_;
    }
    unsafe fn do_grouping(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        __return.write(((*this).grouping_).clone());
        return;
    }
    unsafe fn do_truename(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        __cpp2rust_widen_128(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_numpunct_wchar_t_;
        __cpp2rust_widen_128(__return, c"false".as_ptr());
        return;
    }
}
impl Destructible for std_numpunct_wchar_t_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_wchar_t_;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_wchar_t_::__VTABLE_1));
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
        if !(__cpp2rust_is_classic_25(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_131(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_131(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_59,
                                __cpp2rust_grouping_133(
                                    &raw mut __tmp_59,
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_numpunct_byname_wchar_t_ {
    pub __base: std_numpunct_wchar_t_,
}
impl std_numpunct_byname_wchar_t_ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<std_numpunct_byname_wchar_t_>(c"NSt7__cxx1115numpunct_bynameIwEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_wchar_t_, __base.__base)
                as *mut std_numpunct_byname_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_wchar_t_>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_wchar_t_>() {
                return (base_ptr!(__p, __base) as *mut std_numpunct_wchar_t_).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_wchar_t_, __base.__base)
                as *mut std_numpunct_byname_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_wchar_t_, __base.__base)
                as *mut std_numpunct_byname_wchar_t_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1: std_numpunct_wchar_t__VTable = std_numpunct_wchar_t__VTable {
        __type: TypeInfo::of::<std_numpunct_byname_wchar_t_>(c"NSt7__cxx1115numpunct_bynameIwEE"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_numpunct_byname_wchar_t_, __base)
                as *mut std_numpunct_byname_wchar_t_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_numpunct_byname_wchar_t_>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        do_decimal_point: |__this| unsafe {
            std_numpunct_wchar_t_::do_decimal_point(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_wchar_t_
            ))
        },
        do_thousands_sep: |__this| unsafe {
            std_numpunct_wchar_t_::do_thousands_sep(LvalueRef::bind(
                __this.as_ptr() as *const std_numpunct_wchar_t_
            ))
        },
        do_grouping: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_grouping(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
        do_truename: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_truename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
        do_falsename: |__this, __a0| unsafe {
            std_numpunct_wchar_t_::do_falsename(
                LvalueRef::bind(__this.as_ptr() as *const std_numpunct_wchar_t_),
                __a0,
            )
        },
    };
}
impl std_numpunct_byname_wchar_t_ {
    unsafe fn delete_virtual(__p: *mut std_numpunct_byname_wchar_t_) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_numpunct_byname_wchar_t_ {
    unsafe fn destroy_virtual(this: LvalueRef<std_numpunct_byname_wchar_t_>) {
        let __p = this.as_ptr() as *mut std_numpunct_byname_wchar_t_;
        let __p = base_ptr!(__p, __base.__base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_numpunct_byname_wchar_t_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
        mut references: usize,
    ) {
        let name = name.as_ptr() as *const Vec<libc::c_char>;
        std_numpunct_wchar_t_::constructor_1(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_wchar_t_::__VTABLE_1));
        if !(__cpp2rust_is_classic_25(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_132(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_132(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_60: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_60,
                                __cpp2rust_grouping_133(
                                    &raw mut __tmp_60,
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
impl Destructible for std_numpunct_byname_wchar_t_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_numpunct_byname_wchar_t_;
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_wchar_t_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_wchar_t_::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub unsafe fn __cpp2rust_group_134(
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
                    let mut __tmp_61 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_61);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_62: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_135 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_136 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_62 = CxxAllocator::zero_init());
            basic_string_construct_137(__return, _first, _last, LvalueRef::bind(&mut __tmp_62))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_group_138(
    __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    digits: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut separator: i32,
    grouping: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let digits = digits.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let grouping = grouping.as_ptr() as *const Vec<libc::c_char>;
    if (*grouping).len() <= 1 {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(digits),
        );
        return;
    }
    object!(
        reversed,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    let mut group: usize = 0_usize;
    let mut count: i32 = 0;
    {
        let mut i: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const (*digits)),
            );
        'loop_: while (i) > (0_usize) {
            'for_body: {
                let mut size: libc::c_char = (&(*grouping))[group];
                if ((size as i32) > (0)) && ((size as i32) != (127)) && ((count) == (size as i32)) {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut reversed ) , separator , ) ;
                    count = 0;
                    if ((group).wrapping_add(1_usize)) < ((*grouping).len() - 1) {
                        group.prefix_inc();
                    }
                }
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut reversed ) ,   * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * digits ) ) , ( i ) . wrapping_sub ( 1_usize ) , ) ).as_ptr() as *const i32 )   , ) ;
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_63: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_3(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rbegin_28 ( LvalueRef::bind(&raw mut reversed ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rend_30 ( LvalueRef::bind(&raw mut reversed ) , ) , LvalueRef::bind(temporary!(__tmp_63 = CxxAllocator::zero_init() ) ))
    };
    return;
}
pub unsafe fn __cpp2rust_put_139(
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
        operator_bitand_56(_a, 176 as std__Ios_Fmtflags)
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
pub unsafe fn __cpp2rust_put_140(
    mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    stream: LvalueRef<std_ios_base>,
    mut fill: i32,
    text: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut prefix: usize,
) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    let stream = stream.as_ptr() as *mut std_ios_base;
    let text = text.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let mut width: isize = std_ios_base::width_11(LvalueRef::bind(&raw const (*stream)));
    let mut padding: usize = if (width)
        > (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const (*text)),
        ) as isize)
    {
        (width as usize).wrapping_sub(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const (*text)),
            ),
        )
    } else {
        0_usize
    };
    std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), 0_isize);
    let mut adjust: std__Ios_Fmtflags = {
        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        operator_bitand_56(_a, 176 as std__Ios_Fmtflags)
    };
    let mut before: usize = if (adjust as i32) == ((32 as std__Ios_Fmtflags) as i32) {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const (*text)),
        )
    } else {
        if (adjust as i32) == ((16 as std__Ios_Fmtflags) as i32) {
            prefix
        } else {
            0_usize
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            <= (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const (*text)),
            ))
        {
            'for_body: {
                if (i) == (before) {
                    'loop_: while (padding) > (0_usize) {
                        'for_body: {
                            std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ ) ) ) , fill , ) ;
                            std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
                        }
                        padding.prefix_dec();
                    }
                }
                if   ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * text ) ) , ) )   {   { let _value: i32  =   * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * text ) ) , i , ) ).as_ptr() as *const i32 )   ; std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ ) ) ) , _value , ) }   ;
std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
}
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub static mut id_35: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
    pub unsafe fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: i64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    pub unsafe fn put_5(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: u64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_14_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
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
            operator_bitand_56(_a, 1 as std__Ios_Fmtflags)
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
            temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_64,
                    if value {
                        std_numpunct_char_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_64,
                        );
                    } else {
                        std_numpunct_char_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_64,
                        );
                    }
                );
                __cpp2rust_put_139(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_64),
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
                    operator_bitand_56(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_57(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_58(_a)
                    })
                };
                operator_bitor_57(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_57(_a, 512 as std__Ios_Fmtflags)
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
            operator_bitand_56(_a, flag)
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
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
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
                    let mut __tmp_65 =
                        { std_ctype_char_::widen_10(LvalueRef::bind(&raw const (*kinds)), *text) };
                    (result).pop();
                    (result).push(__tmp_65);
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
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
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
                temporary!(__tmp_66: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    prefix = std::mem::replace( &mut ( * (temporary!(__tmp_66, std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( &raw mut __tmp_66 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) ) ) )  , vec![0]) ;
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
                let mut __tmp_67 = {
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
                (reversed).push(__tmp_67);
                (reversed).push(0)
            };
            value = (value).wrapping_div(radix as u64);
        }
        object!(digits, Vec<libc::c_char>, |digits| {
            temporary!(__tmp_68: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_135 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_136 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_68 = CxxAllocator::zero_init());
                basic_string_construct_137(digits, _first, _last, LvalueRef::bind(&mut __tmp_68))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_46(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        {
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_69: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                digits = std::mem::replace(
                    &mut (*(temporary!(__tmp_69, {
                        let _separator: libc::c_char =
                            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                        temporary!(
                            __tmp_70,
                            std_numpunct_char_::grouping(
                                LvalueRef::bind(&raw const (*marks)),
                                &raw mut __tmp_70,
                            )
                        );
                        __cpp2rust_group_134(
                            &raw mut __tmp_69,
                            LvalueRef::bind(&digits),
                            _separator,
                            LvalueRef::bind(&mut __tmp_70),
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                temporary!(__tmp_72: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_71: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut digits;
                        temporary!(
                            __tmp_71,
                            Constructor::construct(
                                &raw mut __tmp_71,
                                ((temporary!(
                                    __tmp_72 = RandomAccessIterator::Vec((digits).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_141(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_71),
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
            temporary!(__tmp_73: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_73 = {
                        let mut __s = (prefix).clone();
                        __s.append_chars((digits).chars());
                        __s
                    }
                );
                let _prefix: usize = (prefix).len() - 1;
                __cpp2rust_put_139(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_73),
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
            operator_bitand_56(_a, 260 as std__Ios_Fmtflags)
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
                let mut __tmp_75 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_75);
                (result).push(0)
            };
            {
                let mut __tmp_76 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_76);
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
                let mut __tmp_77 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_77);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_79: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_78: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_78,
                        if is_hex {
                            (&raw mut __tmp_78).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_79,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_79,
                                    )
                                );
                                __cpp2rust_group_134(
                                    &raw mut __tmp_78,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_79),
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
                let mut __tmp_80 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_80);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_81 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_81);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_139(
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
            operator_bitand_56(_a, 260 as std__Ios_Fmtflags)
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
                let mut __tmp_82 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_82);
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
                let mut __tmp_83 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_83);
                (result).push(0)
            };
            {
                let mut __tmp_84 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_84);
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
                let mut __tmp_85 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_85);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_87: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_86: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_86,
                        if is_hex {
                            (&raw mut __tmp_86).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_87,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_87,
                                    )
                                );
                                __cpp2rust_group_134(
                                    &raw mut __tmp_86,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_87),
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
                let mut __tmp_88 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_88);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
                {
                    let mut __tmp_89 = {
                        std_ctype_char_::widen_10(
                            LvalueRef::bind(&raw const (*kinds)),
                            *(text).element(next),
                        )
                    };
                    (result).pop();
                    (result).push(__tmp_89);
                    (result).push(0)
                };
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_139(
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
pub static mut id_41: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: std_locale_id = ZeroInitialization::zero_init();
        std_locale_id::constructor_2(&raw mut __v, std_locale___category { value: (2 as i32) });
        __v
    }
});
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    pub __base: std_locale_facet,
    pub __vptr: VPtr<
        std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____VTable,
    >,
}
pub struct std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(
        *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___,
        ::std::any::TypeId,
    ) -> *mut (),
    pub do_put_11: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        bool,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_12: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_13: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_14: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_15: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_16: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_17: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
    pub do_put_18: unsafe fn(
        LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        LvalueRef<std_ios_base>,
        i32,
        *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
}
impl std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    const __VTABLE_0: std_locale_facet_VTable = std_locale_facet_VTable {
        __type: TypeInfo::of::<
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___,
        >(c"St7num_putIwSt19ostreambuf_iteratorIwSt11char_traitsIwEEE"),
        __cast: |__this, __type| unsafe {
            let __p =  derived_ptr!(__this, std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___, __base) as *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>() { return __p.cast(); }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  derived_ptr!(__this, std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___, __base) as *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  derived_ptr!(__this, std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___, __base) as *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
    const __VTABLE_1:
        std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____VTable =
        std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t____VTable {
            __type: TypeInfo::of::<
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___,
            >(c"St7num_putIwSt19ostreambuf_iteratorIwSt11char_traitsIwEEE"),
            __cast: |__this, __type| unsafe {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            do_put_11: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_11(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_12: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_12(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_13: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_13(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_14: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_14(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_15: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_15(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_16: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_16(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_17: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_17(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
            do_put_18: |__this, __a0, __a1, __a2, __a3| unsafe {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_18(LvalueRef::bind( __this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ), __a0,__a1,__a2,__a3,)
            },
        };
    pub unsafe fn do_put_11_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: bool,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_11;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_12_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_12;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_13_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_13;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_14_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_14;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_15_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_15;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_16_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_16;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_17_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_17;
        __f(this, __a0, __a1, __a2, __a3)
    }
    pub unsafe fn do_put_18_virtual(
        this: LvalueRef<
            Const<std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___>,
        >,
        __a0: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        __a1: LvalueRef<std_ios_base>,
        __a2: i32,
        __a3: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let __f = (*(this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ )).__vptr.get().do_put_18;
        __f(this, __a0, __a1, __a2, __a3)
    }
}
impl std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    unsafe fn delete_virtual(
        __p: *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let __p = base_ptr!(__p, __base) as *mut std_locale_facet;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ {
    pub unsafe fn constructor_1(this: *mut Self, mut references: usize) {
        std_locale_facet::constructor_2(&raw mut (*this).__base, references);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__VTABLE_1));
    }
    pub unsafe fn put_3(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_11(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: bool,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        if (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_wchar_t_ = (use_facet_49(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_wchar_t_;
        return {
            temporary!(__tmp_90: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_90,
                    if value {
                        std_numpunct_wchar_t_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_90,
                        );
                    } else {
                        std_numpunct_wchar_t_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_90,
                        );
                    }
                );
                __cpp2rust_put_140(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_90),
                    0_usize,
                )
            }
        };
    }
    unsafe fn do_put_12(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_13(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_signed ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
    }
    unsafe fn do_put_14(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_15(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: u64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_16(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_float_24_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"" .as_ptr() , ) ;
    }
    unsafe fn do_put_17(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: f64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_float_24_long_double ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , c"L" .as_ptr() , ) ;
    }
    unsafe fn do_put_18(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: *const ::libc::c_void,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut flags: std__Ios_Fmtflags =
            std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), {
            let _a: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = {
                    let _a: std__Ios_Fmtflags = flags;
                    operator_bitand_56(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_57(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_58(_a)
                    })
                };
                operator_bitor_57(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_57(_a, 512 as std__Ios_Fmtflags)
        });
        out = std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as u64   , c"" .as_ptr() , ) ;
        std_ios_base::flags_5(LvalueRef::bind(&raw mut (*stream)), flags);
        return out;
    }
    unsafe fn __has(stream: LvalueRef<std_ios_base>, mut flag: std__Ios_Fmtflags) -> bool {
        let stream = stream.as_ptr() as *mut std_ios_base;
        return (({
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, flag)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32);
    }
    unsafe fn __put_signed(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: i64,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
        };
        if ((base as i32) == ((64 as std__Ios_Fmtflags) as i32))
            || ((base as i32) == ((8 as std__Ios_Fmtflags) as i32))
        {
            return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__to_unsigned ( value , ) , c"" .as_ptr() , ) ;
        }
        let mut magnitude: u64 = value as u64;
        if (value) < (0_i64) {
            return std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , ( 0_u64 ) . wrapping_sub ( magnitude ) , c"-" .as_ptr() , ) ;
        }
        return {
            let __object = this;
            let _stream: *mut std_ios_base = stream;
            let _sign: *const libc::c_char  = if std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has ( LvalueRef ::bind ( stream ) ,  2048 as std__Ios_Fmtflags   , ) { c"+" .as_ptr() } else { c"" .as_ptr() } ;
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__put_integer ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , fill , magnitude , _sign , )
        };
    }
    unsafe fn __to_unsigned(mut value: i64) -> u64 {
        return value as u64;
    }
    unsafe fn __widen(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        kinds: LvalueRef<Const<std_ctype_wchar_t_>>,
        mut text: *const libc::c_char,
    ) {
        let kinds = kinds.as_ptr() as *const std_ctype_wchar_t_;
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
        'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) , std_ctype_wchar_t_::widen_10 ( LvalueRef::bind(&raw const ( * kinds ) ) ,   * text   , ) , ) ;
            }
            text.prefix_inc();
        }
        _returned_result.release();
        return;
    }
    unsafe fn __put_integer(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: u64,
        mut sign: *const libc::c_char,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_wchar_t_ = (use_facet_47(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_wchar_t_;
        let mut upper: bool =
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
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
        object!(
            prefix,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |prefix| {
                std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__widen ( prefix , LvalueRef ::bind ( kinds ) , sign , )
            }
        );
        let mut has_base : bool = (   ( value ) != ( 0_u64 )   ) && ( std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has ( LvalueRef ::bind ( stream ) ,  512 as std__Ios_Fmtflags   , ) ) ;
        if (has_base) && ((radix) == (16_u32)) {
            {
                temporary!(__tmp_91: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_91, std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__widen ( &raw mut __tmp_91 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) );
                    assign!(prefix = RvalueRef(__tmp_91))
                }
            };
        }
        object!(reversed, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        let mut __do_while = true;
        'loop_: while __do_while || ((value) != (0_u64)) {
            __do_while = false;
            let mut digit: u32 = ((value).wrapping_rem(radix as u64)) as u32;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut reversed),
                std_ctype_wchar_t_::widen_10(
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
                ),
            );
            value = (value).wrapping_div(radix as u64);
        }
        object!(
            digits,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |digits| {
                temporary!(__tmp_92: CxxAllocator<i32> = ZeroInitialization::zero_init());
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_3(digits, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rbegin_28 ( LvalueRef::bind(&raw mut reversed ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::rend_30 ( LvalueRef::bind(&raw mut reversed ) , ) , LvalueRef::bind(temporary!(__tmp_92 = CxxAllocator::zero_init() ) ))
            }
        );
        let marks: *const std_numpunct_wchar_t_ = (use_facet_49(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_wchar_t_;
        {
            temporary!(__tmp_94: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_93: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_93, {
                    let _separator: i32 =
                        std_numpunct_wchar_t_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                    temporary!(
                        __tmp_94,
                        std_numpunct_wchar_t_::grouping(
                            LvalueRef::bind(&raw const (*marks)),
                            &raw mut __tmp_94,
                        )
                    );
                    __cpp2rust_group_138(
                        &raw mut __tmp_93,
                        LvalueRef::bind(&digits),
                        _separator,
                        LvalueRef::bind(&mut __tmp_94),
                    )
                });
                assign!(digits = RvalueRef(__tmp_93))
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                let __object = &raw mut digits;
                let _position: *mut i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut digits ) , ) ;
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_87_wchar_t_ptr_0 ( LvalueRef::bind(__object) , _position , std_ctype_wchar_t_::widen_10 ( LvalueRef::bind(&raw const ( * kinds ) ) ,   '0' as libc::c_char   , ) , )
            };
        }
        return {
            temporary!(__tmp_95: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_95, {
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & prefix ;
                    operator_add_9(
                        &raw mut __tmp_95,
                        LvalueRef::bind(_a),
                        LvalueRef::bind(&digits),
                    )
                });
                let _prefix: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const prefix ) , ) ;
                __cpp2rust_put_140(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_95),
                    _prefix,
                )
            }
        };
    }
    unsafe fn __put_float_24_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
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
        if std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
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
        let kinds: *const std_ctype_wchar_t_ = (use_facet_47(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_wchar_t_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        object!(result, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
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
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element((next).wrapping_add(1_usize)),
                ),
            );
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const result),
            );
        let marks: *const std_numpunct_wchar_t_ = (use_facet_49(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_wchar_t_;
        object!(digits, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut digits),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
            next.prefix_inc();
        }
        {
            temporary!(__tmp_97: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_96: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_96,
                    if is_hex {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(&raw mut __tmp_96, LvalueRef::bind(& digits )) ;
                    } else {
                        {
                            let _separator: i32 = std_numpunct_wchar_t_::thousands_sep(
                                LvalueRef::bind(&raw const (*marks)),
                            );
                            temporary!(
                                __tmp_97,
                                std_numpunct_wchar_t_::grouping(
                                    LvalueRef::bind(&raw const (*marks)),
                                    &raw mut __tmp_97,
                                )
                            );
                            __cpp2rust_group_138(
                                &raw mut __tmp_96,
                                LvalueRef::bind(&digits),
                                _separator,
                                LvalueRef::bind(&mut __tmp_97),
                            )
                        };
                    }
                );
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut result ) , LvalueRef ::bind ( & mut __tmp_96 ) , )
            }
        };
        if (   ( next ) < ( end )   ) && ( ! ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::empty ( LvalueRef::bind(&raw const digits ) , ) ) ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'e' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'E' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'p' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'P' as libc::c_char ) as i32   )   ) { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut result ) , std_numpunct_wchar_t_::decimal_point ( LvalueRef::bind(&raw const ( * marks ) ) , ) , ) ;
next .prefix_inc() ;
}
        'loop_: while (next) < (end) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut result ) , std_ctype_wchar_t_::widen_10 ( LvalueRef::bind(&raw const ( * kinds ) ) ,  *(text ).element( next  )  , ) , ) ;
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_140(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
    unsafe fn __put_float_24_long_double(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__,
        stream: LvalueRef<std_ios_base>,
        mut fill: i32,
        mut value: f64,
        mut length: *const libc::c_char,
    ) -> std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
        let this =  this.as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        let stream = stream.as_ptr() as *mut std_ios_base;
        let mut kind: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*stream)));
            operator_bitand_56(_a, 260 as std__Ios_Fmtflags)
        };
        let mut upper: bool =
            std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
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
        if std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
            LvalueRef::bind(stream),
            2048 as std__Ios_Fmtflags,
        ) {
            {
                (format).append_chars(&['+' as libc::c_char]);
            };
        }
        if std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__has(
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
        let kinds: *const std_ctype_wchar_t_ = (use_facet_47(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_wchar_t_;
        let mut next: usize = 0_usize;
        let mut end: usize = size as usize;
        object!(result, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        if (((*(text).element(0_usize)) as i32) == (('-' as libc::c_char) as i32))
            || (((*(text).element(0_usize)) as i32) == (('+' as libc::c_char) as i32))
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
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
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut result),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element((next).wrapping_add(1_usize)),
                ),
            );
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(&raw const result),
            );
        let marks: *const std_numpunct_wchar_t_ = (use_facet_49(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_wchar_t_;
        object!(digits, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((next) < (end))
            && (((*(text).element(next)) as i32) >= (('0' as libc::c_char) as i32))
            && (((*(text).element(next)) as i32) <= (('9' as libc::c_char) as i32))
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut digits),
                std_ctype_wchar_t_::widen_10(
                    LvalueRef::bind(&raw const (*kinds)),
                    *(text).element(next),
                ),
            );
            next.prefix_inc();
        }
        {
            temporary!(__tmp_99: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_98: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_98,
                    if is_hex {
                        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(&raw mut __tmp_98, LvalueRef::bind(& digits )) ;
                    } else {
                        {
                            let _separator: i32 = std_numpunct_wchar_t_::thousands_sep(
                                LvalueRef::bind(&raw const (*marks)),
                            );
                            temporary!(
                                __tmp_99,
                                std_numpunct_wchar_t_::grouping(
                                    LvalueRef::bind(&raw const (*marks)),
                                    &raw mut __tmp_99,
                                )
                            );
                            __cpp2rust_group_138(
                                &raw mut __tmp_98,
                                LvalueRef::bind(&digits),
                                _separator,
                                LvalueRef::bind(&mut __tmp_99),
                            )
                        };
                    }
                );
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut result ) , LvalueRef ::bind ( & mut __tmp_98 ) , )
            }
        };
        if (   ( next ) < ( end )   ) && ( ! ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::empty ( LvalueRef::bind(&raw const digits ) , ) ) ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'e' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'E' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'p' as libc::c_char ) as i32   )   ) && (   (   (  *(text ).element( next  )  ) as i32   ) != (   ( 'P' as libc::c_char ) as i32   )   ) { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut result ) , std_numpunct_wchar_t_::decimal_point ( LvalueRef::bind(&raw const ( * marks ) ) , ) , ) ;
next .prefix_inc() ;
}
        'loop_: while (next) < (end) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut result ) , std_ctype_wchar_t_::widen_10 ( LvalueRef::bind(&raw const ( * kinds ) ) ,  *(text ).element( next  )  , ) , ) ;
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_140(
            out,
            LvalueRef::bind(stream),
            fill,
            LvalueRef::bind(&result),
            prefix,
        );
    }
}
impl Destructible
    for std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___  ;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::__VTABLE_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
static mut table_125: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
            std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
            __v
        }
    });
static mut all_126: std::cell::LazyCell<[u16; 10]> = std::cell::LazyCell::new(|| unsafe {
    [
        256 as u16,
        512 as u16,
        1024 as u16,
        2048 as u16,
        4096 as u16,
        8192 as u16,
        16384 as u16,
        2 as u16,
        4 as u16,
        1 as u16,
    ]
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
                operator_bitor_64(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_63(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_100: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_100 = make_error_code_51(std_io_errc_stream,)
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
                operator_bitor_64(_a, state)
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
            operator_bitand_63(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_65(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_63(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_65(LvalueRef::bind(_a), state)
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
            operator_bitor_57(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_89)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_86)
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
pub struct std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub __base: std_ios_base,
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    tie_: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    fill_: i32,
    has_fill_: bool,
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>(
            c"St9basic_iosIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                __base
            ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>) {
        let __p = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(__p, __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_64(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_63(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_101: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_101 = make_error_code_51(std_io_errc_stream,)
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
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        {
            let __object = this;
            let _state: std__Ios_Iostate = {
                let _a: std__Ios_Iostate = (*this).__base.state_;
                operator_bitor_64(_a, state)
            };
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::clear(
                LvalueRef::bind(__object),
                _state,
            )
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_63(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn tie_14(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return (*this).tie_;
    }
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    ) -> *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let mut old: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    pub unsafe fn rdbuf_16(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return (*this).buffer_;
    }
    pub unsafe fn fill_19(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return if (*this).has_fill_ {
            (*this).fill_
        } else {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::widen(
                LvalueRef::bind(this),
                ' ' as libc::c_char,
            )
        };
    }
    pub unsafe fn widen(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        return std_ctype_wchar_t_::widen_10(
            LvalueRef::bind(
                &raw const (*((use_facet_47(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_wchar_t_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_65(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_63(_a, 1 as std__Ios_Iostate)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            ::libcc2rs::rethrow();
        }
    }
    pub unsafe fn __set_state(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_65(LvalueRef::bind(_a), state)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).tie_).write(std::ptr::null_mut());
        (&raw mut (*this).fill_).write(0_i32);
        (&raw mut (*this).has_fill_).write(false);
    }
    unsafe fn init(
        this: LvalueRef<Self>,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        (*this).__base.flags_ = {
            let _a: std__Ios_Fmtflags = 4096 as std__Ios_Fmtflags;
            operator_bitor_57(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_89)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_86)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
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
impl Destructible for std_basic_ios_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_ios_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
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
            operator_bitand_56(_a, 8192 as std__Ios_Fmtflags)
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
    pub unsafe fn operator_shl_9(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            if std_basic_ostream_char__std_char_traits_char__::__is_decimal(LvalueRef::bind(
                (this).cast_const(),
            )) {
                (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this),
                    value as i64,
                ))
                .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__
            } else {
                (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                    LvalueRef::bind(this),
                    (value as u32) as i64,
                ))
                .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__
            },
        );
    }
    pub unsafe fn operator_shl_12(
        this: LvalueRef<Self>,
        mut value: u64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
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
                    operator_bitand_56(_a, 176 as std__Ios_Fmtflags)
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
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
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
            std::ptr::null_mut(),
        );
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
    unsafe fn __is_decimal(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_char__std_char_traits_char__;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base));
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
        };
        return ((base as i32) != ((64 as std__Ios_Fmtflags) as i32))
            && ((base as i32) != ((8 as std__Ios_Fmtflags) as i32));
    }
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_102: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_103: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_102 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_103 = char_traits_eof_104() as i32);
                        char_traits_eq_int_type_105(
                            LvalueRef::bind(&mut __tmp_102),
                            LvalueRef::bind(&mut __tmp_103),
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
    unsafe fn __insert_37_long(
        this: LvalueRef<Self>,
        mut value: i64,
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
                    temporary!(__tmp_104: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_104 = {
                                let __object = &raw const ( * ((use_facet_45 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_3 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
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
    unsafe fn __insert_37_unsigned_long(
        this: LvalueRef<Self>,
        mut value: u64,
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
                    temporary!(__tmp_105: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_105 = {
                                let __object = &raw const ( * ((use_facet_45 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_5 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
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
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_wchar_t__sentry {
    stream_: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    ok_: bool,
}
impl std_basic_ostream_wchar_t__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).ok_).write(false);
        if (!((std_basic_ios_wchar_t__std_char_traits_wchar_t__::tie_14(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )))
        .is_null()))
            && (std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
                &raw const (*(*stream).__vbase_ptr),
            )))
        {
            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::flush(LvalueRef::bind(
                &raw mut (*std_basic_ios_wchar_t__std_char_traits_wchar_t__::tie_14(
                    LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
                )),
            ));
        }
        if std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            (*this).ok_ = true;
        } else if std_basic_ios_wchar_t__std_char_traits_wchar_t__::bad(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                4 as std__Ios_Iostate,
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_wchar_t__sentry;
        return (*this).ok_;
    }
}
impl Destructible for std_basic_ostream_wchar_t__sentry {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__sentry;
        if ((({
            let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr).__base,
            ));
            operator_bitand_56(_a, 8192 as std__Ios_Fmtflags)
        }) as i32)
            != (((0) as std__Ios_Fmtflags) as i32))
            && (!(libcc2rs::uncaught_exceptions() > 0))
            && (std_basic_ios_wchar_t__std_char_traits_wchar_t__::good(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            && (!((std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr),
            )))
            .is_null()))
            && ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pubsync(LvalueRef::bind(
                &raw mut (*std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                    LvalueRef::bind(&raw const (*(*(*this).stream_).__vbase_ptr)),
                )),
            ))) == (-1_i32))
        {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_state(
                LvalueRef::bind(&raw mut (*(*(*this).stream_).__vbase_ptr)),
                1 as std__Ios_Iostate,
            );
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_ostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shl_9(
        this: LvalueRef<Self>,
        mut value: i32,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        return LvalueRef::bind(
            if std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__is_decimal(LvalueRef::bind(
                (this).cast_const(),
            )) {
                (std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__insert_37_long(
                    LvalueRef::bind(this),
                    value as i64,
                ))
                .as_ptr()
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__
            } else {
                (std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__insert_37_long(
                    LvalueRef::bind(this),
                    (value as u32) as i64,
                ))
                .as_ptr()
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__
            },
        );
    }
    pub unsafe fn flush(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        if !((std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(LvalueRef::bind(
            &raw const (*(*this).__vbase_ptr),
        )))
        .is_null())
        {
            object!(
                ok,
                std_basic_ostream_wchar_t__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
            );
            if std_basic_ostream_wchar_t__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
                let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
                match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                    if (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pubsync(
                        LvalueRef::bind(
                            &raw mut (*std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                                LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                            )),
                        ),
                    )) == (-1_i32)
                    {
                        state = 1 as std__Ios_Iostate;
                    };
                    ::libcc2rs::Flow::Next
                }) {
                    Ok(::libcc2rs::Flow::Next) => {}
                    Err(__caught) => {
                        std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_bad(
                            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                        );
                    }
                    _ => unreachable!(),
                };
                if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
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
        mut chars: *const i32,
        mut n: isize,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        object!(
            ok,
            std_basic_ostream_wchar_t__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_wchar_t__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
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
                    operator_bitand_56(_a, 176 as std__Ios_Fmtflags)
                }) as i32)
                    == ((32 as std__Ios_Fmtflags) as i32);
                good = ((left)
                    || (std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__pad(
                        LvalueRef::bind(this),
                        padding,
                    )))
                    && ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sputn(
                        LvalueRef::bind(
                            &raw mut (*std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16(
                                LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                            )),
                        ),
                        chars,
                        n,
                    )) == (n))
                    && ((!(left))
                        || (std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__pad(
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
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if !(good) {
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    1 as std__Ios_Iostate,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self) {
        Self::constructor_2_base(this, true)
    }
    unsafe fn constructor_2_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
    }
    unsafe fn __is_decimal(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let mut base: std__Ios_Fmtflags = {
            let _a: std__Ios_Fmtflags =
                std_ios_base::flags_4(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base));
            operator_bitand_56(_a, 74 as std__Ios_Fmtflags)
        };
        return ((base as i32) != ((64 as std__Ios_Fmtflags) as i32))
            && ((base as i32) != ((8 as std__Ios_Fmtflags) as i32));
    }
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let mut fill: i32 = std_basic_ios_wchar_t__std_char_traits_wchar_t__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_106: u32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_107: u32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_106 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_wchar_t__std_char_traits_wchar_t__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_107 = char_traits_eof_109() as u32);
                        char_traits_eq_int_type_110(
                            LvalueRef::bind(&mut __tmp_106),
                            LvalueRef::bind(&mut __tmp_107),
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
    unsafe fn __insert_37_long(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        object!(
            ok,
            std_basic_ostream_wchar_t__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_wchar_t__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                object!(
                    out,
                    std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__::constructor_1(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_108: std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t__::failed(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_108 = {
                                    let __object = &raw const ( * ((use_facet_48 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___ ) ) ;
                                    let _stream: *mut std_ios_base =
                                        &mut (*(*this).__vbase_ptr).__base;
                                    let _fill: i32 =
                                        std_basic_ios_wchar_t__std_char_traits_wchar_t__::fill_19(
                                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                        );
                                    std_num_put_wchar_t__std_ostreambuf_iterator_wchar_t__std_char_traits_wchar_t___::put_3 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
                                }
                            ))),
                        ),
                    )
                } {
                    state = 1 as std__Ios_Iostate;
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*this).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ostream_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(this),
            LvalueRef::bind(other),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_shl_142(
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
pub unsafe fn operator_shl_143(
    out: LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>,
    mut text: *const i32,
) -> LvalueRef<std_basic_ostream_wchar_t__std_char_traits_wchar_t__> {
    let out = out.as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__;
    if (text).is_null() {
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::setstate(
            LvalueRef::bind(&raw mut (*(*out).__vbase_ptr)),
            1 as std__Ios_Iostate,
        );
        return LvalueRef::bind(out);
    }
    return LvalueRef::bind(
        ({
            let __object = &raw mut (*out);
            let _chars: *const i32 = text;
            let _n: isize = (char_traits_length_144(text) as usize) as isize;
            std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__put_text(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    );
}
pub unsafe fn operator_shl_145(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut text: *const libc::c_char,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    if (text).is_null() {
        std_basic_ios_char__std_char_traits_char__::setstate(
            LvalueRef::bind(&raw mut (*(*out).__vbase_ptr)),
            1 as std__Ios_Iostate,
        );
        return LvalueRef::bind(out);
    }
    return LvalueRef::bind(
        ({
            let __object = &raw mut (*out);
            let _chars: *const libc::c_char = text;
            let _n: isize = (char_traits_length_146(text) as usize) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_147(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    text: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let text = text.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind(
        ({
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: isize = ((*text).len() - 1) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(&raw mut (*out)),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_148(
    out: RvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    value: *const [libc::c_char; 5],
) -> RvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__> {
    let out = out.as_ptr()
        as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*out).__base;
        operator_shl_145(LvalueRef::bind(_out), (*value).as_ptr())
    };
    return RvalueRef::bind(out);
}
pub unsafe fn operator_shl_149(
    out: RvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    value: LvalueRef<Const<i32>>,
) -> RvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__> {
    let out = out.as_ptr()
        as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
    let value = value.as_ptr() as *const i32;
    std_basic_ostream_char__std_char_traits_char__::operator_shl_9(
        LvalueRef::bind(&raw mut (*out).__base),
        *value,
    );
    return RvalueRef::bind(out);
}
pub unsafe fn operator_shl_150(
    out: RvalueRef<
        std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    >,
    value: *const [i32; 5],
) -> RvalueRef<std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> {
    let out = out.as_ptr()
        as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
        let _out: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ = &mut (*out).__base;
        operator_shl_143(LvalueRef::bind(_out), (*value).as_ptr())
    };
    return RvalueRef::bind(out);
}
pub unsafe fn operator_shl_151(
    out: RvalueRef<
        std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    >,
    value: LvalueRef<Const<i32>>,
) -> RvalueRef<std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> {
    let out = out.as_ptr()
        as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let value = value.as_ptr() as *const i32;
    std_basic_ostream_wchar_t__std_char_traits_wchar_t__::operator_shl_9(
        LvalueRef::bind(&raw mut (*out).__base),
        *value,
    );
    return RvalueRef::bind(out);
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
pub struct std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    count_: isize,
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>(
            c"St13basic_istreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        Self::constructor_1_base(this, true, buffer)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::swap(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            LvalueRef::bind((*other).__vbase_ptr),
        );
        swap(
            ((&mut (*this).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
            ((&mut (*other).count_ as *mut isize).cast::<i64>()).bind_lvalue(),
        );
    }
}
impl Destructible for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        (*this).count_ = 0_isize;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
impl MoveAssignable for std_basic_istream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__>,
    ) -> LvalueRef<std_basic_istream_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        let other = other.as_ptr() as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__;
        std_basic_istream_wchar_t__std_char_traits_wchar_t__::swap(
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
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    pub __base: std_basic_istream_wchar_t__std_char_traits_wchar_t__,
    pub __base_1: std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>(
            c"St14basic_iostreamIwSt11char_traitsIwEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_istream_wchar_t__std_char_traits_wchar_t__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return (base_ptr!(__p, __base_1)
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_iostream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
                    std_basic_istream_wchar_t__std_char_traits_wchar_t__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_istream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>::owner(
                (derived_ptr!(
                    __this,
                    std_basic_ios_wchar_t__std_char_traits_wchar_t__,
                    __base
                ) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    as *mut _,
            ) as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn delete_virtual(__p: *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_iostream_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let __p = this.as_ptr() as *mut std_basic_iostream_wchar_t__std_char_traits_wchar_t__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {}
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
pub static mut __cpp2rust_cout_buffer_152: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_152),
            ))
        });
        __static
    }
});
pub static mut cout_154: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_152,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_154),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    mode_: std__Ios_Openmode,
    buffer_: *mut libc::c_char,
    size_: usize,
    data_: CxxVector<libc::c_char>,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
            >(c"NSt7__cxx1115basic_stringbufIcSt11char_traitsIcESaIcEEE"),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    >()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                    __base
                )
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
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
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::setbuf(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekpos(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,__a1,)
            },
            sync: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::showmanyc(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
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
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::underflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), )
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_char__std_char_traits_char__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::pbackfail(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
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
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::overflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__  , std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__, __base) as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__  ), __a0,)
            },
        };
    pub unsafe fn underflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) -> isize {
        std_basic_streambuf_char__std_char_traits_char__::showmanyc_virtual(LvalueRef::bind(
            base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            ) as *mut std_basic_streambuf_char__std_char_traits_char__,
        ))
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::pbackfail_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i32,
    ) -> i32 {
        std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
        )
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr()
                    as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_2(this: *mut Self, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn str_8(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        __return.write(
            std::slice::from_raw_parts(
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_24(
                    LvalueRef::bind(this),
                ),
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                    LvalueRef::bind(this),
                ),
            )
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
        );
        return;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return char_traits_eof_104() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_104() as i32;
        }
        return char_traits_to_int_type_102(LvalueRef::bind(
            &(*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))),
        )) as i32;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return -1_i32 as isize;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        return ((std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        )) as usize)
            .wrapping_sub(
                std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_104() as i32;
        }
        if {
            temporary!(__tmp_109: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_109 = char_traits_eof_104() as i32);
                char_traits_eq_int_type_105(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_109))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_155(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_110: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_110 = char_traits_to_char_type_106(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_156(
                    LvalueRef::bind(&mut __tmp_110),
                    LvalueRef::bind(
                        &(*std_basic_streambuf_char__std_char_traits_char__::gptr(
                            LvalueRef::bind(&raw const (*this).__base),
                        )
                        .offset((-1_i32) as isize)),
                    ),
                )
            }
        };
        if (!(same))
            && (!(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
                LvalueRef::bind((this).cast_const()),
                16 as std__Ios_Openmode,
            )))
        {
            return char_traits_eof_104() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_106(LvalueRef::bind(&c)) as libc::c_char;
        }
        return c;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: i32) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        )) {
            return char_traits_eof_104() as i32;
        }
        if {
            temporary!(__tmp_111: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_111 = char_traits_eof_104() as i32);
                char_traits_eq_int_type_105(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_111))
            }
        } {
            return char_traits_not_eof_155(LvalueRef::bind(&c)) as i32;
        }
        let mut grows: bool = (std_basic_streambuf_char__std_char_traits_char__::pptr(
            LvalueRef::bind(&raw const (*this).__base),
        )) == (std_basic_streambuf_char__std_char_traits_char__::epptr(
            LvalueRef::bind(&raw const (*this).__base),
        ));
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut written: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            if !(((*this).buffer_).is_null()) {
                {
                    temporary!(__tmp_112: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_112 = (*this).buffer_)).bind_parameter_object(),
                        (&mut ((*this).buffer_.offset(((*this).size_) as isize)))
                            .bind_parameter_object(),
                    )
                };
                (*this).buffer_ = std::ptr::null_mut();
            }
            CxxVector::resize(
                (&mut (*this).data_).bind_lvalue(),
                if (((*this).data_).size()) < (256_usize) {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this).data_).size())
                },
            );
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                read,
                written,
            );
        }
        (*std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_106(LvalueRef::bind(&c)) as libc::c_char;
        std_basic_streambuf_char__std_char_traits_char__::pbump(
            LvalueRef::bind(&raw mut (*this).__base),
            1,
        );
        if grows {
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
                LvalueRef::bind(this),
            );
        }
        return c;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut chars: *mut libc::c_char,
        mut n: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if (!((chars).is_null())) && ((n) >= (0_isize)) {
            (*this).buffer_ = chars;
            (*this).size_ = n as usize;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                0_usize,
                0_usize,
            );
        }
        return &mut (*this).__base as *mut std_basic_streambuf_char__std_char_traits_char__;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut reads: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                8 as std__Ios_Openmode,
            );
        let mut writes: bool =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                which,
                16 as std__Ios_Openmode,
            );
        if (   ( ! ( reads ) ) && ( ! ( writes ) )   ) || (   ( reads ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  8 as std__Ios_Openmode   , ) ) )   ) || (   ( writes ) && ( ! ( std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  16 as std__Ios_Openmode   , ) ) )   ) || (   ( reads ) && ( writes ) && (   (   from as i32   ) == (   (1 as std__Ios_Seekdir ) as i32   )   )   ) { return { let mut __v: std_fpos___mbstate_t_  = ZeroInitialization::zero_init(); std_fpos___mbstate_t_::constructor_2(&raw mut __v,   - 1_i32 as i64   ) ;
__v } ;
}
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = (*this).size_ as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                ((std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::eback(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            } else {
                ((std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::pbase(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            };
        }
        let mut target: i64 = (base) + (offset);
        if ((target) < (0_i64)) || ((target) > ((*this).size_ as i64)) {
            return {
                let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                __v
            };
        }
        let mut read: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        {
            let _read: usize = if reads { target as usize } else { read };
            let _written: usize = if writes { target as usize } else { written };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                _read,
                _written,
            )
        };
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, target);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::seekoff_virtual ( LvalueRef::bind(this ) , std_fpos___mbstate_t_::to_i64 ( LvalueRef::bind(&raw const position ) , ) ,  0 as std__Ios_Seekdir   , which , ) ;
    }
    unsafe fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({
            let _a: std__Ios_Openmode = mode;
            operator_bitand_61(_a, bit)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
            (*this).mode_,
            bit,
        );
    }
    unsafe fn __offset(mut begin: *const libc::c_char, mut next: *const libc::c_char) -> usize {
        return (((next as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize;
    }
    unsafe fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut written: usize = {
            let _begin: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const libc::c_char =
                (std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                _begin, _next,
            )
        };
        return if (written) > ((*this).size_) {
            written
        } else {
            (*this).size_
        };
    }
    unsafe fn __update(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut end: usize =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__end(
                LvalueRef::bind((this).cast_const()),
            );
        if (end) != ((*this).size_) {
            (*this).size_ = end;
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            let mut read: usize = {
                let _begin: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                let _next: *const libc::c_char =
                    (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )))
                    .cast_const();
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__offset(
                    _begin, _next,
                )
            };
            let mut data: *mut libc::c_char =
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                    LvalueRef::bind(this),
                );
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
    }
    unsafe fn __data_23(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            (*this).buffer_
        } else {
            ((*this).data_).data()
        };
    }
    unsafe fn __data_24(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            ((*this).buffer_).cast_const()
        } else {
            ((*this).data_).data().cast_const()
        };
    }
    unsafe fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        let mut data: *mut libc::c_char =
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_23(
                LvalueRef::bind(this),
            );
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _next: *mut libc::c_char = data.offset((read) as isize);
                let _end: *mut libc::c_char = data.offset(((*this).size_) as isize);
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
        if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = data;
                let _end: *mut libc::c_char = data.offset(
                    (if !(((*this).buffer_).is_null()) {
                        (*this).size_
                    } else {
                        ((*this).data_).size()
                    }) as isize,
                );
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _end,
                )
            };
            'loop_: while (written) > (0_usize) {
                let mut count: i32 = if (written) > (((1) << (30)) as usize) {
                    (1) << (30)
                } else {
                    written as i32
                };
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(&raw mut (*this).__base),
                    count,
                );
                written = (written).wrapping_sub(count as usize);
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub __base: std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    mode_: std__Ios_Openmode,
    buffer_: *mut i32,
    size_: usize,
    data_: CxxVector<i32>,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    const __VTABLE_0: std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable =
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t___VTable {
            __type: TypeInfo::of::<
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >(c"NSt7__cxx1115basic_stringbufIwSt11char_traitsIwESaIwEEE"),
            __cast: |__this, __type| unsafe {
                let __p =  derived_ptr!(__this, std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type == ::std::any::TypeId::of::<std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>() { return __p.cast(); }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p =  derived_ptr!(__this, std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p =  derived_ptr!(__this, std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            imbue: |__this, __a0| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::imbue(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                )
            },
            setbuf: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::setbuf(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), __a0,__a1,)
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::seekoff(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), __a0,__a1,__a2,)
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::seekpos(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), __a0,__a1,)
            },
            sync: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sync(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            showmanyc: |__this| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::showmanyc(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), )
            },
            xsgetn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsgetn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            underflow: |__this| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::underflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), )
            },
            uflow: |__this| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow(LvalueRef::bind(
                    __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
                ))
            },
            pbackfail: |__this, __a0| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::pbackfail(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), __a0,)
            },
            xsputn: |__this, __a0, __a1| unsafe {
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::xsputn(
                    LvalueRef::bind(__this.as_ptr()
                        as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__),
                    __a0,
                    __a1,
                )
            },
            overflow: |__this, __a0| unsafe {
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::overflow(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__, __base) as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ), __a0,)
            },
        };
    pub unsafe fn underflow_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), )
    }
    pub unsafe fn showmanyc_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) -> isize {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::showmanyc_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), )
    }
    pub unsafe fn pbackfail_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
        __a0: u32,
    ) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbackfail_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), __a0,)
    }
    pub unsafe fn overflow_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
        __a0: u32,
    ) -> u32 {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), __a0,)
    }
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
        __a0: *mut i32,
        __a1: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setbuf_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), __a0,__a1,)
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekoff_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), __a0,__a1,__a2,)
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::seekpos_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  , __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__  ), __a0,__a1,)
    }
}
impl std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let __p =
            base_ptr!(__p, __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let __p =
            base_ptr!(__p, __base) as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_2(this: *mut Self, mut mode: std__Ios_Openmode) {
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::constructor_1(
            &raw mut (*this).__base,
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__VTABLE_0));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn str_8(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this =  this.as_ptr() as *const std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return, std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data_24 ( LvalueRef::bind(this ) , ) , std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__end ( LvalueRef::bind(this ) , ) , LvalueRef::bind(& ( * this ) . allocator_ )) ;
        return;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if !(std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return char_traits_eof_109() as u32;
        }
        std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_109() as u32;
        }
        return char_traits_to_int_type_107(LvalueRef::bind(
            &(*std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))),
        )) as u32;
    }
    unsafe fn showmanyc(this: LvalueRef<Self>) -> isize {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if !(std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return -1_i32 as isize;
        }
        std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__update(
            LvalueRef::bind(this),
        );
        return ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        )) as usize)
            .wrapping_sub(
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize,
            )
            .cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut c: u32) -> u32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::eback(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_109() as u32;
        }
        if {
            temporary!(__tmp_113: u32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_113 = char_traits_eof_109() as u32);
                char_traits_eq_int_type_110(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_113))
            }
        } {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_157(LvalueRef::bind(&c)) as u32;
        }
        let mut same: bool = {
            temporary!(__tmp_114: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_114 = char_traits_to_char_type_111(LvalueRef::bind(&c),) as i32);
                char_traits_eq_11(
                    LvalueRef::bind(&mut __tmp_114),
                    LvalueRef::bind(
                        &(*std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(
                            LvalueRef::bind(&raw const (*this).__base),
                        )
                        .offset((-1_i32) as isize)),
                    ),
                )
            }
        };
        if ( ! ( same ) ) && ( ! ( std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  16 as std__Ios_Openmode   , ) ) ) { return   char_traits_eof_109 ( ) as u32   ;
}
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_111(LvalueRef::bind(&c)) as i32;
        }
        return c;
    }
    unsafe fn overflow(this: LvalueRef<Self>, mut c: u32) -> u32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if !(std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        )) {
            return char_traits_eof_109() as u32;
        }
        if {
            temporary!(__tmp_115: u32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_115 = char_traits_eof_109() as u32);
                char_traits_eq_int_type_110(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_115))
            }
        } {
            return char_traits_not_eof_157(LvalueRef::bind(&c)) as u32;
        }
        let mut grows: bool = (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(
            LvalueRef::bind(&raw const (*this).__base),
        )) == (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::epptr(
            LvalueRef::bind(&raw const (*this).__base),
        ));
        if grows {
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__update ( LvalueRef::bind(this ) , ) ;
            let mut read: usize = {
                let _begin: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::eback(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                let _next: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset ( _begin , _next , )
            };
            let mut written: usize = {
                let _begin: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbase(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                let _next: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset ( _begin , _next , )
            };
            if !(((*this).buffer_).is_null()) {
                {
                    temporary!(__tmp_116: *mut i32 = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_116 = (*this).buffer_)).bind_parameter_object(),
                        (&mut ((*this).buffer_.offset(((*this).size_) as isize)))
                            .bind_parameter_object(),
                    )
                };
                (*this).buffer_ = std::ptr::null_mut();
            }
            CxxVector::resize(
                (&mut (*this).data_).bind_lvalue(),
                if (((*this).data_).size()) < (256_usize) {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this).data_).size())
                },
            );
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_pointers ( LvalueRef::bind(this ) , read , written , ) ;
        }
        (*std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_111(LvalueRef::bind(&c)) as i32;
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbump(
            LvalueRef::bind(&raw mut (*this).__base),
            1,
        );
        if grows {
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__update ( LvalueRef::bind(this ) , ) ;
        }
        return c;
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut chars: *mut i32,
        mut n: isize,
    ) -> *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (!((chars).is_null())) && ((n) >= (0_isize)) {
            (*this).buffer_ = chars;
            (*this).size_ = n as usize;
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_pointers ( LvalueRef::bind(this ) , 0_usize , 0_usize , ) ;
        }
        return &mut (*this).__base as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut reads: bool =
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__is(
                which,
                8 as std__Ios_Openmode,
            );
        let mut writes: bool =
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__is(
                which,
                16 as std__Ios_Openmode,
            );
        if (   ( ! ( reads ) ) && ( ! ( writes ) )   ) || (   ( reads ) && ( ! ( std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  8 as std__Ios_Openmode   , ) ) )   ) || (   ( writes ) && ( ! ( std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has ( LvalueRef::bind(( this ) .cast_const() ) ,  16 as std__Ios_Openmode   , ) ) )   ) || (   ( reads ) && ( writes ) && (   (   from as i32   ) == (   (1 as std__Ios_Seekdir ) as i32   )   )   ) { return { let mut __v: std_fpos___mbstate_t_  = ZeroInitialization::zero_init(); std_fpos___mbstate_t_::constructor_2(&raw mut __v,   - 1_i32 as i64   ) ;
__v } ;
}
        std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__update(
            LvalueRef::bind(this),
        );
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = (*this).size_ as i64;
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            base = if reads {
                ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::eback(
                            LvalueRef::bind(&raw const (*this).__base),
                        ) as usize,
                    )
                    .cast_signed()
                    / ::std::mem::size_of::<i32>().cast_signed()) as i64
            } else {
                ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbase(
                            LvalueRef::bind(&raw const (*this).__base),
                        ) as usize,
                    )
                    .cast_signed()
                    / ::std::mem::size_of::<i32>().cast_signed()) as i64
            };
        }
        let mut target: i64 = (base) + (offset);
        if ((target) < (0_i64)) || ((target) > ((*this).size_ as i64)) {
            return {
                let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                __v
            };
        }
        let mut read: usize = {
            let _begin: *const i32 =
                (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::eback(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const i32 = (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(
                LvalueRef::bind(&raw const (*this).__base),
            ))
            .cast_const();
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset(
                _begin, _next,
            )
        };
        let mut written: usize = {
            let _begin: *const i32 =
                (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const i32 = (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(
                LvalueRef::bind(&raw const (*this).__base),
            ))
            .cast_const();
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset(
                _begin, _next,
            )
        };
        {
            let _read: usize = if reads { target as usize } else { read };
            let _written: usize = if writes { target as usize } else { written };
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_pointers ( LvalueRef::bind(this ) , _read , _written , )
        };
        return {
            let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
            std_fpos___mbstate_t_::constructor_2(&raw mut __v, target);
            __v
        };
    }
    unsafe fn seekpos(
        this: LvalueRef<Self>,
        mut position: std_fpos___mbstate_t_,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::seekoff_virtual ( LvalueRef::bind(this ) , std_fpos___mbstate_t_::to_i64 ( LvalueRef::bind(&raw const position ) , ) ,  0 as std__Ios_Seekdir   , which , ) ;
    }
    unsafe fn __is(mut mode: std__Ios_Openmode, mut bit: std__Ios_Openmode) -> bool {
        return (({
            let _a: std__Ios_Openmode = mode;
            operator_bitand_61(_a, bit)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut bit: std__Ios_Openmode) -> bool {
        let this =  this.as_ptr() as *const std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        return std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__is ( ( * this ) . mode_ , bit , ) ;
    }
    unsafe fn __offset(mut begin: *const i32, mut next: *const i32) -> usize {
        return (((next as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<i32>().cast_signed()) as i64) as usize;
    }
    unsafe fn __end(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        let mut written: usize = {
            let _begin: *const i32 =
                (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbase(LvalueRef::bind(
                    &raw const (*this).__base,
                )))
                .cast_const();
            let _next: *const i32 = (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pptr(
                LvalueRef::bind(&raw const (*this).__base),
            ))
            .cast_const();
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset(
                _begin, _next,
            )
        };
        return if (written) > ((*this).size_) {
            written
        } else {
            (*this).size_
        };
    }
    unsafe fn __update(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut end: usize =
            std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__end(
                LvalueRef::bind((this).cast_const()),
            );
        if (end) != ((*this).size_) {
            (*this).size_ = end;
        }
        if std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            let mut read: usize = {
                let _begin: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::eback(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                let _next: *const i32 =
                    (std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::gptr(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .cast_const();
                std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__offset ( _begin , _next , )
            };
            let mut data : *mut i32 = std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data_23 ( LvalueRef::bind(this ) , ) ;
            {
                let _begin: *mut i32 = data;
                let _next: *mut i32 = data.offset((read) as isize);
                let _end: *mut i32 = data.offset(((*this).size_) as isize);
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
    }
    unsafe fn __data_23(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !(((*this).buffer_).is_null()) {
            (*this).buffer_
        } else {
            ((*this).data_).data()
        };
    }
    unsafe fn __data_24(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this =  this.as_ptr() as *const std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        return if !(((*this).buffer_).is_null()) {
            ((*this).buffer_).cast_const()
        } else {
            ((*this).data_).data().cast_const()
        };
    }
    unsafe fn __set_pointers(this: LvalueRef<Self>, mut read: usize, mut written: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut data : *mut i32 = std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data_23 ( LvalueRef::bind(this ) , ) ;
        if std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut i32 = data;
                let _next: *mut i32 = data.offset((read) as isize);
                let _end: *mut i32 = data.offset(((*this).size_) as isize);
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
        if std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut i32 = data;
                let _end: *mut i32 = data.offset(
                    (if !(((*this).buffer_).is_null()) {
                        (*this).size_
                    } else {
                        ((*this).data_).size()
                    }) as isize,
                );
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::setp(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _end,
                )
            };
            'loop_: while (written) > (0_usize) {
                let mut count: i32 = if (written) > (((1) << (30)) as usize) {
                    (1) << (30)
                } else {
                    written as i32
                };
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::pbump(
                    LvalueRef::bind(&raw mut (*this).__base),
                    count,
                );
                written = (written).wrapping_sub(count as usize);
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_ostream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_ostringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ios_char__std_char_traits_char__>() {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            &raw mut (*this).buffer_,
            16 as std__Ios_Openmode,
        );
        {
            let _buffer: *mut std_basic_streambuf_char__std_char_traits_char__ =
                &mut (*this).buffer_.__base
                    as *mut std_basic_streambuf_char__std_char_traits_char__;
            std_basic_ios_char__std_char_traits_char__::init(
                LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                _buffer,
            )
        };
    }
    pub unsafe fn str_12(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_8(
            LvalueRef::bind(&raw const (*this).buffer_),
            __return,
        );
        return;
    }
}
impl Destructible for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub __vbase_ptr: *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__,
    pub __vbase: VirtualBase<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    pub __base: std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    buffer_: std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
}
impl std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >(c"NSt7__cxx1119basic_ostringstreamIwSt11char_traitsIwESaIwEEE"),
        __cast: |__this, __type| unsafe {
            let __p =  VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__ >::owner((derived_ptr!(__this, std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__ ) as *mut _) as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>() { return __p.cast(); }
            if __type
                == ::std::any::TypeId::of::<std_basic_ostream_wchar_t__std_char_traits_wchar_t__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_ios_wchar_t__std_char_traits_wchar_t__>()
            {
                return (virtual_base_ptr!(__p, __vbase_ptr)
                    as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<(std_basic_ostream_wchar_t__std_char_traits_wchar_t__, std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__)>() { return __p.cast(); }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =  VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__ >::owner((derived_ptr!(__this, std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__ ) as *mut _) as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =  VirtualBase::<std_basic_ios_wchar_t__std_char_traits_wchar_t__ >::owner((derived_ptr!(__this, std_basic_ios_wchar_t__std_char_traits_wchar_t__, __base) as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__ ) as *mut _) as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<
            std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let __p =  this.as_ptr() as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Self::constructor_1_base(this, true)
    }
    pub unsafe fn constructor_1_base(this: *mut Self, __complete: bool) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_wchar_t__std_char_traits_wchar_t__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(&std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__VTABLE_0));
        std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(&raw mut (*this).buffer_,  16 as std__Ios_Openmode   ) ;
        {
            let _buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__ =
                &mut (*this).buffer_.__base
                    as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
            std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
                LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                _buffer,
            )
        };
    }
    pub unsafe fn str_12(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this =  this.as_ptr() as *const std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::str_8(
            LvalueRef::bind(&raw const (*this).buffer_),
            __return,
        );
        return;
    }
}
impl Destructible
    for std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  ;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(&std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct S {
    pub v: Vec<libc::c_char>,
}
impl S {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
    }
}
impl Destructible for S {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut S;
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct T {
    pub __base: S,
}
impl T {
    pub unsafe fn str(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const T;
        __return.write(((*this).__base.v).clone());
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        S::constructor_1(&raw mut (*this).__base);
    }
}
pub unsafe fn add_158(s: RvalueRef<T>, mut t: *const libc::c_char) -> RvalueRef<T> {
    let s = s.as_ptr() as *mut T;
    {
        let __s = ::std::slice::from_raw_parts(t, libc::strlen(t)).to_vec();
        ((*s).__base.v).append_chars(&__s);
    };
    return RvalueRef::bind(s);
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut i: i32 = 1;
    object!(s, Vec<libc::c_char>, |s| {
        temporary!(__tmp_117: std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ = ZeroInitialization::zero_init());
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12 ( LvalueRef::bind(& (   * ((  { let _out: *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__  = & mut ( * ((  { temporary!(__tmp_117, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1(&raw mut __tmp_117) ); operator_shl_148 ( RvalueRef ::bind ( & mut __tmp_117 ) , & std::mem::transmute(*b"i = \0") , ) }   ).as_ptr() as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ ) ) ; operator_shl_149 ( RvalueRef ::bind ( _out ) , LvalueRef ::bind ( & i ) , ) }   ).as_ptr() as *mut std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ )   ) ) , s , )
    });
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_154));
            operator_shl_147(LvalueRef::bind(_out), LvalueRef::bind(&s))
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_142(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    object!(u, Vec<libc::c_char>, |u| {
        temporary!(__tmp_118: T = ZeroInitialization::zero_init());
        T::str(
            LvalueRef::bind(
                &(*((add_158(
                    RvalueRef::bind(
                        ({
                            temporary!(__tmp_118, T::constructor_1(&raw mut __tmp_118));
                            add_158(RvalueRef::bind(&mut __tmp_118), c"a".as_ptr())
                        })
                        .as_ptr() as *mut T,
                    ),
                    c"b".as_ptr(),
                ))
                .as_ptr() as *mut T)),
            ),
            u,
        )
    });
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_154));
            operator_shl_147(LvalueRef::bind(_out), LvalueRef::bind(&u))
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_142(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    object!(w, std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
    object!(
        ws,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |ws| {
            temporary!(__tmp_119: std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::str_12 ( LvalueRef::bind(& ( * ((  { let _out: *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & mut ( * ((  { temporary!(__tmp_119, std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(&raw mut __tmp_119) ); operator_shl_150 ( RvalueRef ::bind ( & mut __tmp_119 ) , & [105 as i32 , 32 as i32 , 61 as i32 , 32 as i32 , 0 as i32 , ] , ) }   ).as_ptr() as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ; operator_shl_151 ( RvalueRef ::bind ( _out ) , LvalueRef ::bind ( & i ) , ) }   ).as_ptr() as *mut std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ) , ws , )
        }
    );
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                LvalueRef::bind(
                    &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_154)),
                ),
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind(&raw const ws),
                ) as u64,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_142(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    0
}
pub unsafe fn allocator_allocate_159(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_locale_facet {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    return <CxxAllocator<std___cpp2rust_locale_facet> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_160(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_161(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_162(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_163(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_164(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_165(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_166(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_167(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_168(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_169(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_170(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_171(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(<std___cpp2rust_locale_facet>::default());
        __p
    };
}
pub unsafe fn allocator_construct_172(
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
pub unsafe fn allocator_construct_173(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
    args: LvalueRef<Const<std___cpp2rust_locale_facet>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    let args = args.as_ptr() as *const std___cpp2rust_locale_facet;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_174(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
    args: RvalueRef<std___cpp2rust_locale_facet>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    let args = args.as_ptr() as *mut std___cpp2rust_locale_facet;
    {
        let __p: *mut std___cpp2rust_locale_facet = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_175(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(0 as libc::c_char);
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
pub unsafe fn allocator_construct_178(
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
pub unsafe fn allocator_construct_181(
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
pub unsafe fn allocator_destroy_182(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
}
pub unsafe fn allocator_destroy_183(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_184(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_185(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_186(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_operator_EqualEqual_187(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_188(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_construct_137(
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
                let mut __tmp_120 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_120);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_rbegin_135(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_121: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_121 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_136(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_122: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_122 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_insert_141(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_124: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_124 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_123,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_123).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_125: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_125 = vec![c; (1_usize) as usize]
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
pub unsafe fn basic_string_operator_EqualEqual_26(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        == ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn char_traits_eq_11(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_156(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_length_144(mut chars: *const i32) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while (*chars.offset((n) as isize)) != (0_i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_length_146(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_103(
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
pub unsafe fn char_traits_copy_108(
    mut to: *mut i32,
    mut from: *const i32,
    mut n: usize,
) -> *mut i32 {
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
pub unsafe fn char_traits_eof_104() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_eof_109() -> u32 {
    return -1_i32 as u32;
}
pub unsafe fn char_traits_to_int_type_102(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_int_type_107(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.as_ptr() as *const i32;
    {
        {
            return (*c) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_106(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_to_char_type_111(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.as_ptr() as *const u32;
    return (*c) as i32;
}
pub unsafe fn char_traits_eq_int_type_105(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_int_type_110(
    a: LvalueRef<Const<u32>>,
    b: LvalueRef<Const<u32>>,
) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_155(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
}
pub unsafe fn char_traits_not_eof_157(c: LvalueRef<Const<u32>>) -> u32 {
    let c = c.as_ptr() as *const u32;
    return if (*c) == (-1_i32 as u32) { 0_u32 } else { *c };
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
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
impl Destructible for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::destroy is never defined"
        )
    }
}
impl MoveAssignable for std_basic_iostream_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_iostream_wchar_t__std_char_traits_wchar_t__::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_ostringstream_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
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
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_8);
    std::cell::LazyCell::force(&*&raw const none_15);
    std::cell::LazyCell::force(&*&raw const ctype_16);
    std::cell::LazyCell::force(&*&raw const numeric_17);
    std::cell::LazyCell::force(&*&raw const collate_18);
    std::cell::LazyCell::force(&*&raw const time_19);
    std::cell::LazyCell::force(&*&raw const monetary_20);
    std::cell::LazyCell::force(&*&raw const messages_21);
    std::cell::LazyCell::force(&*&raw const all_22);
    std::cell::LazyCell::force(&*&raw const boolalpha_68);
    std::cell::LazyCell::force(&*&raw const dec_69);
    std::cell::LazyCell::force(&*&raw const fixed_70);
    std::cell::LazyCell::force(&*&raw const hex_71);
    std::cell::LazyCell::force(&*&raw const internal_72);
    std::cell::LazyCell::force(&*&raw const left_73);
    std::cell::LazyCell::force(&*&raw const oct_74);
    std::cell::LazyCell::force(&*&raw const right_75);
    std::cell::LazyCell::force(&*&raw const scientific_76);
    std::cell::LazyCell::force(&*&raw const showbase_77);
    std::cell::LazyCell::force(&*&raw const showpoint_78);
    std::cell::LazyCell::force(&*&raw const showpos_79);
    std::cell::LazyCell::force(&*&raw const skipws_80);
    std::cell::LazyCell::force(&*&raw const unitbuf_81);
    std::cell::LazyCell::force(&*&raw const uppercase_82);
    std::cell::LazyCell::force(&*&raw const adjustfield_83);
    std::cell::LazyCell::force(&*&raw const basefield_84);
    std::cell::LazyCell::force(&*&raw const floatfield_85);
    std::cell::LazyCell::force(&*&raw const badbit_86);
    std::cell::LazyCell::force(&*&raw const eofbit_87);
    std::cell::LazyCell::force(&*&raw const failbit_88);
    std::cell::LazyCell::force(&*&raw const goodbit_89);
    std::cell::LazyCell::force(&*&raw const app_90);
    std::cell::LazyCell::force(&*&raw const ate_91);
    std::cell::LazyCell::force(&*&raw const binary_92);
    std::cell::LazyCell::force(&*&raw const in_93);
    std::cell::LazyCell::force(&*&raw const out_94);
    std::cell::LazyCell::force(&*&raw const trunc_95);
    std::cell::LazyCell::force(&*&raw const __noreplace_96);
    std::cell::LazyCell::force(&*&raw const beg_97);
    std::cell::LazyCell::force(&*&raw const cur_98);
    std::cell::LazyCell::force(&*&raw const end_99);
    std::cell::LazyCell::force(&*&raw const upper_112);
    std::cell::LazyCell::force(&*&raw const lower_113);
    std::cell::LazyCell::force(&*&raw const alpha_114);
    std::cell::LazyCell::force(&*&raw const digit_115);
    std::cell::LazyCell::force(&*&raw const xdigit_116);
    std::cell::LazyCell::force(&*&raw const space_117);
    std::cell::LazyCell::force(&*&raw const print_118);
    std::cell::LazyCell::force(&*&raw const graph_119);
    std::cell::LazyCell::force(&*&raw const cntrl_120);
    std::cell::LazyCell::force(&*&raw const punct_121);
    std::cell::LazyCell::force(&*&raw const alnum_122);
    std::cell::LazyCell::force(&*&raw const blank_123);
    std::cell::LazyCell::force(&*&raw const table_size_124);
    std::cell::LazyCell::force(&*&raw const id_33);
    std::cell::LazyCell::force(&*&raw const id_39);
    std::cell::LazyCell::force(&*&raw const id_37);
    std::cell::LazyCell::force(&*&raw const id_43);
    std::cell::LazyCell::force(&*&raw const id_35);
    std::cell::LazyCell::force(&*&raw const id_41);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_152);
    std::cell::LazyCell::force(&*&raw const cout_154);
}
