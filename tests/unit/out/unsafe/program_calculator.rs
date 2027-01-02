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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__
{
    base_:
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, u32) ; type Pointer = *mut (Vec<libc::c_char>, u32) ; type Reference = LvalueRef<(Vec<libc::c_char>, u32) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__
{
    base_: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true__ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, u32) ; type Pointer = *const (Vec<libc::c_char>, u32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, u32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
pub unsafe fn operator_sub_1(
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_char_ {
    __empty: EmptyObject,
}
impl std_hash_char_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: libc::c_char) -> usize {
        let this = this.as_ptr() as *const std_hash_char_;
        return value as usize;
    }
}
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_bad_cast>) {
        let _a0 = _a0.as_ptr() as *mut std_bad_cast;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_exception::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_bad_cast::__VTABLE_0));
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_char_ {
    __empty: EmptyObject,
}
impl std_equal_to_char_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<libc::c_char>>,
        b: LvalueRef<Const<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_char_;
        let a = a.as_ptr() as *const libc::c_char;
        let b = b.as_ptr() as *const libc::c_char;
        return ((*a) as i32) == ((*b) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: EmptyObject,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ = *a;
            operator_lt_2(_a, basic_string_convert_3(LvalueRef::bind(b)))
        };
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return {
            let _a: std_basic_string_view_char__std_char_traits_char__ =
                basic_string_convert_3(LvalueRef::bind(a));
            operator_lt_4(_a, *b)
        };
    }
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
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
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    args: LvalueRef<Const<(libc::c_char, Op)>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    let args = args.as_ptr() as *const (libc::c_char, Op);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_char__Op__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_char__Op__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args_1: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: RvalueRef<u64>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args_1 = args_1.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut u64;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_1(__p, LvalueRef::bind(args_1 ), RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, u32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    args: RvalueRef<(Vec<libc::c_char>, u32)>,
) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, u32);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    args: LvalueRef<(libc::c_char, Op)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    let args = args.as_ptr() as *mut (libc::c_char, Op);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_char__Op__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_char__Op__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    args: RvalueRef<(libc::c_char, Op)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    let args = args.as_ptr() as *mut (libc::c_char, Op);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = Box::leak(Box::new(
                <std___cpp2rust_hash_node_std_pair_const_char__Op__>::zero_init(),
            ));
            std___cpp2rust_hash_node_std_pair_const_char__Op__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    mut object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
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
    __return: *mut CxxAllocator<(Vec<libc::c_char>, u32)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_14(
    __return: *mut CxxAllocator<(libc::c_char, Op)>,
    allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_15(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    let b = b.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    let b = b.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_19(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<CxxAllocator<(libc::c_char, Op)>>,
    other: LvalueRef<CxxAllocator<(libc::c_char, Op)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(libc::c_char, Op)>;
    let other = other.as_ptr() as *mut CxxAllocator<(libc::c_char, Op)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_21(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, u32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, u32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, u32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, u32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_22(
    allocator: LvalueRef<CxxAllocator<(libc::c_char, Op)>>,
    other: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(libc::c_char, Op)>;
    let other = other.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>;
    {}
}
pub static mut npos_23: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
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
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const libc::c_char) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char__std_char_traits_char__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<libc::c_char>> {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        if (pos) > ((*this).size_) {
            throwing___throw_out_of_range_24(c"basic_string_view::substr".as_ptr());
        }
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                (*this).data_.offset((pos) as isize),
                if (n) < (((*this).size_).wrapping_sub(pos)) {
                    n
                } else {
                    ((*this).size_).wrapping_sub(pos)
                },
            );
            __v
        };
    }
    pub unsafe fn compare_28(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_25(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_25(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if ((*this).size_) < (other.size_) {
            -1_i32
        } else {
            if ((*this).size_) > (other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub unsafe fn find_44(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_26(
                    LvalueRef::bind(&(*(*this).data_.offset((pos) as isize))),
                    LvalueRef::bind(&c),
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_6: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_6 = 0 as libc::c_char);
                char_traits_eq_26(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
pub unsafe fn operator_eq_27(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_lt_2(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
pub unsafe fn operator_lt_4(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return (std_basic_string_view_char__std_char_traits_char__::compare_28(
        LvalueRef::bind(&raw const a),
        b,
    )) < (0);
}
pub unsafe fn operator_shl_28(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    {
        return LvalueRef::bind({
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = out;
                temporary!(
                    __tmp_7 = std::slice::from_raw_parts(
                        std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                            &raw const chars
                        ),),
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            &raw const chars
                        ),)
                    )
                    .to_vec()
                    .iter()
                    .copied()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
                );
                operator_shl_29(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_7))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_literal_sv_30(
    mut chars: *const libc::c_char,
    mut n: usize,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, chars, n);
        __v
    };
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
pub unsafe fn __cpp2rust_locale_lock_32() -> LvalueRef<bool> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut locked_33)));
}
pub static mut none_34: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut ctype_35: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1 });
pub static mut numeric_36: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (1) });
pub static mut collate_37: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (2) });
pub static mut time_38: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (3) });
pub static mut monetary_39: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (4) });
pub static mut messages_40: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { (1) << (5) });
pub static mut all_41: std::cell::LazyCell<i32> =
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
                (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
            ))
        );
        if ((*this).index_) == (0_usize) {
            (*(&raw const (*this).index_).cast_mut()) =
                *(*std::cell::LazyCell::force_mut(&mut *&raw mut last_42)).prefix_inc();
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        (&raw mut (*this).impl__).write(std::ptr::null_mut());
        let global: *const std_locale = (__cpp2rust_global_locale_43()).as_ptr() as *mut std_locale;
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: LvalueRef<Const<std_locale>>,
        mut name: *const libc::c_char,
        mut categories: i32,
    ) {
        let other = other.as_ptr() as *const std_locale;
        {
            temporary!(__tmp_8: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_8,
                    std_locale::constructor_3(&raw mut __tmp_8, name)
                )),
                categories,
            )
        };
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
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
pub unsafe fn __cpp2rust_is_classic_44(name: LvalueRef<Const<Vec<libc::c_char>>>) -> bool {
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
            && (basic_string_operator_EqualEqual_45(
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
            }
        });
        Constructor::construct(
            &raw mut (*this).names,
            (7_usize, (name).bind_lvalue_const()),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
            }
        });
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_locale_impl>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_locale_impl;
        (&raw mut (*this).references).write(1_usize);
        (&raw mut (*this).is_named).write((*other).is_named);
        Constructor::construct(&raw mut (*this).facets, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).facets));
            }
        });
        Constructor::construct(
            &raw mut (*this).names,
            ((&(*other).names).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).names));
            }
        });
        object!(
            lock,
            std___cpp2rust_lock::constructor_1(LvalueRef::bind(
                (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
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
            throwing_vector_resize_46(
                LvalueRef::bind(&mut (*this).facets),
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
                    (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
                ))
            );
            if (index) >= (((*this).facets).size()) {
                throwing_vector_resize_46(
                    LvalueRef::bind(&mut (*this).facets),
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
                (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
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
                            (__tmp_9, __tmp_10) => {
                                (*__tmp_10) = (*__tmp_9).clone();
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
                        let mut __tmp_11 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_47))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_11, libc::strlen(__tmp_11)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_48))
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
                temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_12 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_12),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_13: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_13 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_13),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_15: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                temporary!(
                                    __tmp_15,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_15).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_15,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_49,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_15).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_14, __tmp_16) => {
                                    (*__tmp_16) = std::mem::replace(&mut (*__tmp_14), vec![0]);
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
                            temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_17 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_18 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_49,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_18,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_18).add(i) != 0)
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
                                temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    temporary!(__tmp_20, {
                                        let _pos: usize = begin;
                                        let _n: usize = if (end) == (usize::MAX) {
                                            usize::MAX
                                        } else {
                                            (end).wrapping_sub(begin)
                                        };
                                        throwing_basic_string_substr_50(
                                            &raw mut __tmp_20,
                                            LvalueRef::bind(&text),
                                            _pos,
                                            _n,
                                        )
                                    })
                                        as *mut Vec<libc::c_char>,
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_19, __tmp_21) => {
                                        (*__tmp_21) = std::mem::replace(&mut (*__tmp_19), vec![0]);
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
                (__tmp_22, __tmp_23) => {
                    (*__tmp_23) = (*__tmp_22).clone();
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
                if __cpp2rust_is_classic_44(LvalueRef::bind(it)) {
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
                    temporary!(__tmp_24: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_24,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_24,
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
        let _noexcept = ::libcc2rs::NoExcept::new();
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
        classic_51_guard.init_unsafe(|| unsafe {
            let __static: Box<std_locale> = {
                let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
                std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const classic_51);
        });
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_51)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_43() -> LvalueRef<std_locale> {
    global_52_guard.init_unsafe(|| unsafe {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_2(
                &raw mut *__v,
                LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
            );
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const global_52);
    });
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_52)),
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
        let global: *mut std_locale = (__cpp2rust_global_locale_43()).as_ptr() as *mut std_locale;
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
                    (__cpp2rust_locale_lock_32()).as_ptr() as *mut bool
                ))
            );
            swap(
                (&mut (*global).impl__).bind_lvalue(),
                (&mut (*old).impl__).bind_lvalue(),
            );
        }
        if {
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (*temporary!(
                __tmp_25,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_25,)
            )) != {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        } {
            {
                temporary!(__tmp_26: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_26,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_26,)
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
        if __cpp2rust_is_classic_44(LvalueRef::bind(name)) {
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
        if __cpp2rust_is_classic_44(LvalueRef::bind(name)) {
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
pub unsafe fn __cpp2rust_find_facet_53(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_54))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_54))),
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
pub unsafe fn __cpp2rust_find_facet_55(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_56))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_56))),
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
pub unsafe fn __cpp2rust_find_facet_57(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_58))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_58))),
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
pub unsafe fn use_facet_59(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_53(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_60(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_55(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_61(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_57(LvalueRef::bind(loc));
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
static mut locked_33: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
static mut last_42: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 0_usize });
static mut kinds_47: std::cell::LazyCell<[*const libc::c_char; 12]> =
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
static mut order_48: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_49: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut classic_51: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_51),
            ))
        });
        __static
    }
});
static classic_51_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut global_52: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_52),
            ))
        });
        __static
    }
});
static global_52_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
            LvalueRef::bind((generic_category_62()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_62()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_27: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_27 = make_error_code_63(e,)))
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
            LvalueRef::bind((system_category_64()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_64()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_65(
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
            temporary!(__tmp_28: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_28 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_65(LvalueRef::bind(&mut __tmp_28), LvalueRef::bind(condition))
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
            let mut __tmp_29 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_29,
                (0..).take_while(|&i| *(__tmp_29).add(i) != 0).count() + 1,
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
            let mut __tmp_30 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_30,
                (0..).take_while(|&i| *(__tmp_30).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_62()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_62() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_66);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_66)).__base);
}
pub unsafe fn system_category_64() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_67);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_67)).__base);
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
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_31,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_31,)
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
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_32 = {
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
                                __tmp_33,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_33,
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
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_34 = std::slice::from_raw_parts(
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
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_35 = std::slice::from_raw_parts(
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
static mut category_66: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_66),
                ))
            });
            __static
        }
    });
static mut category_67: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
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
pub unsafe fn operator_bitand_68(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_69(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_70(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_71(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_69(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_37, __tmp_36) => {
                __tmp_36.write(__tmp_37);
                __tmp_36
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_72(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_68(_a, b)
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
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub unsafe fn operator_bitand_73(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_74(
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
pub unsafe fn operator_bitand_75(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_76(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_77(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_76(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_41, __tmp_40) => {
                __tmp_40.write(__tmp_41);
                __tmp_40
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
            let mut __tmp_42 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_42,
                (0..).take_while(|&i| *(__tmp_42).add(i) != 0).count() + 1,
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
pub unsafe fn iostream_category_78() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_79);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_79)).__base);
}
pub unsafe fn make_error_code_63(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_78()).as_ptr() as *const std_error_category),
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
pub static mut boolalpha_80: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_81: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_82: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_83: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_84: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_85: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_86: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_87: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_88: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_89: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_90: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_91: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_92: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_93: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_94: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_95: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_69(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_69(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_96: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_69(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_69(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_97: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_69(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_98: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_99: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_100: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_101: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_102: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_103: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_104: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_105: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_106: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_107: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_108: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_109: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_110: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_111: std::cell::LazyCell<std__Ios_Seekdir> =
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ios_base_failure>>) {
        let _a0 = _a0.as_ptr() as *const std_ios_base_failure;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_ios_base_failure::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ios_base_failure>) {
        let _a0 = _a0.as_ptr() as *mut std_ios_base_failure;
        std_system_error::constructor_9(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
            operator_bitor_assign_71(LvalueRef::bind(_a), flags)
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
                operator_bitand_68(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_70(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_68(_a, mask)
            };
            operator_bitor_69(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_72(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_70(_a)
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
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_112);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_112)) = sync;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_113)).postfix_inc();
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
            operator_bitor_69(_a, 2 as std__Ios_Fmtflags)
        });
        (&raw mut (*this).precision_).write(6_isize);
        (&raw mut (*this).width_).write(0_isize);
        (&raw mut (*this).state_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).exceptions_).write(0 as std__Ios_Iostate);
        (&raw mut (*this).callbacks_).write(std::ptr::null_mut());
        (&raw mut (*this).words_).write(std::ptr::null_mut());
        std_locale::constructor_1(&raw mut (*this).locale_);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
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
                operator_bitor_assign_77(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_75(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_43: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_43,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_43,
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
        let _noexcept = ::libcc2rs::NoExcept::new();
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
pub unsafe fn showbase_114(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_6(
        LvalueRef::bind(&raw mut (*stream)),
        512 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn left_115(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        32 as std__Ios_Fmtflags,
        176 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn right_116(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        128 as std__Ios_Fmtflags,
        176 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn dec_117(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        2 as std__Ios_Fmtflags,
        74 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn hex_118(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        8 as std__Ios_Fmtflags,
        74 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn fixed_119(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        4 as std__Ios_Fmtflags,
        260 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
static mut category_79: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_79),
                ))
            });
            __static
        }
    });
static mut synced_112: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_113: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
    pub unsafe fn snextc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return if {
            temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_45: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_44 = std_basic_streambuf_char__std_char_traits_char__::sbumpc(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_45 = char_traits_eof_120() as i32);
                char_traits_eq_int_type_121(
                    LvalueRef::bind(&mut __tmp_44),
                    LvalueRef::bind(&mut __tmp_45),
                )
            }
        } {
            char_traits_eof_120() as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(this))
        };
    }
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: i32 = char_traits_to_int_type_122(LvalueRef::bind(&(*(*this).gptr_))) as i32;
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
            char_traits_to_int_type_122(LvalueRef::bind(&(*(*this).gptr_))) as i32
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
            return char_traits_to_int_type_122(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_122(LvalueRef::bind(&c)) as i32,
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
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
                char_traits_copy_123(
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
                    temporary!(__tmp_46 = char_traits_eof_120() as i32);
                    char_traits_eq_int_type_121(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_46))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_124(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_120() as i32;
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
                temporary!(__tmp_48 = char_traits_eof_120() as i32);
                char_traits_eq_int_type_121(
                    LvalueRef::bind(&mut __tmp_47),
                    LvalueRef::bind(&mut __tmp_48),
                )
            }
        } {
            return char_traits_eof_120() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_122(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_120() as i32;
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
                char_traits_copy_123(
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
                                char_traits_to_int_type_122(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_50 = char_traits_eof_120() as i32);
                    char_traits_eq_int_type_121(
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
        return char_traits_eof_120() as i32;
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
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: u32 = char_traits_to_int_type_125(LvalueRef::bind(&(*(*this).gptr_))) as u32;
            (*this).gptr_.prefix_inc();
            return c;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::uflow_virtual(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn sgetc(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return if ((*this).gptr_) != ((*this).egptr_) {
            char_traits_to_int_type_125(LvalueRef::bind(&(*(*this).gptr_))) as u32
        } else {
            std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                LvalueRef::bind(this),
            )
        };
    }
    pub unsafe fn sputc(this: LvalueRef<Self>, mut c: i32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if ((*this).pptr_) != ((*this).epptr_) {
            (*(*this).pptr_) = c;
            (*this).pptr_.prefix_inc();
            return char_traits_to_int_type_125(LvalueRef::bind(&c)) as u32;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_125(LvalueRef::bind(&c)) as u32,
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).locale_));
            }
        });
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
                char_traits_copy_126(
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
                    temporary!(__tmp_51 = char_traits_eof_127() as u32);
                    char_traits_eq_int_type_128(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_51))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_129(LvalueRef::bind(&c)) as i32;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_127() as u32;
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
                temporary!(__tmp_53 = char_traits_eof_127() as u32);
                char_traits_eq_int_type_128(
                    LvalueRef::bind(&mut __tmp_52),
                    LvalueRef::bind(&mut __tmp_53),
                )
            }
        } {
            return char_traits_eof_127() as u32;
        }
        let mut c: u32 = char_traits_to_int_type_125(LvalueRef::bind(&(*(*this).gptr_))) as u32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_127() as u32;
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
                char_traits_copy_126(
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
                    temporary!(__tmp_54 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual ( LvalueRef::bind(this ) ,   char_traits_to_int_type_125 ( LvalueRef ::bind ( & ( * chars . offset ( ( written ) as isize ) ) ) , ) as u32   , ) );
                    temporary!(__tmp_55 = char_traits_eof_127() as u32);
                    char_traits_eq_int_type_128(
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
        return char_traits_eof_127() as u32;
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
pub struct std_istreambuf_iterator_char____proxy {
    value_: libc::c_char,
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
}
impl std_istreambuf_iterator_char____proxy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut value: libc::c_char,
        mut buffer: *mut std_basic_streambuf_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).buffer_).write(buffer);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut std_basic_streambuf_char__std_char_traits_char__,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        )) as libc::c_char;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        return {
            let mut __v: std_istreambuf_iterator_char____proxy = ZeroInitialization::zero_init();
            std_istreambuf_iterator_char____proxy::constructor_1(
                &raw mut __v,
                std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                    &raw mut (*(*this).buffer_),
                )) as libc::c_char,
                (*this).buffer_,
            );
            __v
        };
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
            this,
        )) as i32)
            == (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                &raw const (*other),
            )) as i32);
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (((*this).buffer_).is_null())
            || ((std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                &raw mut (*(*this).buffer_),
            ))) == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_wchar_t____proxy {
    value_: i32,
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
}
impl std_istreambuf_iterator_wchar_t____proxy {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut value: i32,
        mut buffer: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
    ) {
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).buffer_).write(buffer);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    buffer_: *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__,
}
impl std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        )) as i32;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_wchar_t____proxy {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return {
            let mut __v: std_istreambuf_iterator_wchar_t____proxy = ZeroInitialization::zero_init();
            std_istreambuf_iterator_wchar_t____proxy::constructor_1(
                &raw mut __v,
                std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
                    &raw mut (*(*this).buffer_),
                )) as i32,
                (*this).buffer_,
            );
            __v
        };
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    ) -> bool {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        let other =
            other.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return (std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
            LvalueRef::bind(this),
        ) as i32)
            == (std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::__at_end(
                LvalueRef::bind(&raw const (*other)),
            ) as i32);
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            this.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        return (((*this).buffer_).is_null())
            || ((std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sgetc(LvalueRef::bind(
                &raw mut (*(*this).buffer_),
            ))) == (-1_i32 as u32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_eq_130(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    return std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_eq_131(
    a: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    return std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_ne_132(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    return !(std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
pub unsafe fn operator_ne_133(
    a: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
    return !(std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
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
pub static mut upper_134: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_135: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_136: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_137: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_138: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_139: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_140: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_141: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_142: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_143: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_144: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_145: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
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
pub static mut table_size_146: std::cell::LazyCell<usize> =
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        table_147_guard.init_unsafe(|| unsafe {
            let __static: std___cpp2rust_ctype_table = {
                let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
                std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const table_147);
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_147))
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
pub static mut id_54: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(this));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_ctype_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_ctype_byname_char_::__VTABLE_1));
        (&raw mut (*this).name_).write((*name).clone());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).name_));
            }
        });
        (&raw mut (*this).is_classic_).write(__cpp2rust_is_classic_44(LvalueRef::bind(name)));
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
pub unsafe fn __cpp2rust_widen_148(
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
pub unsafe fn __cpp2rust_from_locale_149(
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
pub unsafe fn __cpp2rust_character_150(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_149(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_151(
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
pub static mut id_58: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_0));
        (&raw mut (*this).__vptr).write(VPtr::new(&std_numpunct_char_::__VTABLE_1));
        (&raw mut (*this).point_).write('.' as libc::c_char);
        (&raw mut (*this).separator_).write(',' as libc::c_char);
        (&raw mut (*this).grouping_).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).grouping_));
            }
        });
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
        __cpp2rust_widen_148(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_148(__return, c"false".as_ptr());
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr)
            .write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_0));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_numpunct_byname_char_::__VTABLE_1));
        if !(__cpp2rust_is_classic_44(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_150(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_150(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_59: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_59,
                                __cpp2rust_grouping_151(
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
pub unsafe fn __cpp2rust_group_152(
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
                    let mut __tmp_60 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_60);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_61: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_153 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_154 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_61 = CxxAllocator::zero_init());
            basic_string_construct_155(__return, _first, _last, LvalueRef::bind(&mut __tmp_61))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_put_156(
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
        operator_bitand_68(_a, 176 as std__Ios_Fmtflags)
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
pub static mut id_56: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_0,
        ));
        (&raw mut (*this).__vptr).write(VPtr::new(
            &std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__VTABLE_1,
        ));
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
    pub unsafe fn put_7(
        this: LvalueRef<Const<Self>>,
        mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
        stream: LvalueRef<std_ios_base>,
        mut fill: libc::c_char,
        mut value: f64,
    ) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
        let this = this.as_ptr()
            as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___;
        let stream = stream.as_ptr() as *mut std_ios_base;
        return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_16_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill , value , ) ;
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
            operator_bitand_68(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_61(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        return {
            temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_62,
                    if value {
                        std_numpunct_char_::truename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_62,
                        );
                    } else {
                        std_numpunct_char_::falsename(
                            LvalueRef::bind(&raw const (*names)),
                            &raw mut __tmp_62,
                        );
                    }
                );
                __cpp2rust_put_156(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_62),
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
                    operator_bitand_68(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_69(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_70(_a)
                    })
                };
                operator_bitor_69(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_69(_a, 512 as std__Ios_Fmtflags)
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
            operator_bitand_68(_a, flag)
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
            operator_bitand_68(_a, 74 as std__Ios_Fmtflags)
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
                    let mut __tmp_63 =
                        { std_ctype_char_::widen_10(LvalueRef::bind(&raw const (*kinds)), *text) };
                    (result).pop();
                    (result).push(__tmp_63);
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
            operator_bitand_68(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_59(LvalueRef::bind(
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
                temporary!(__tmp_64: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    prefix = std::mem::replace( &mut ( * (temporary!(__tmp_64, std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::__widen ( &raw mut __tmp_64 , LvalueRef ::bind ( kinds ) , ( * if upper {   c"0X".as_ptr().cast::<[ libc::c_char ; 3] >()   } else {   c"0x".as_ptr().cast::<[ libc::c_char ; 3] >()   } ) .as_ptr() , ) ) ) )  , vec![0]) ;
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
                let mut __tmp_65 = {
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
                (reversed).push(__tmp_65);
                (reversed).push(0)
            };
            value = (value).wrapping_div(radix as u64);
        }
        object!(digits, Vec<libc::c_char>, |digits| {
            temporary!(__tmp_66: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_153 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_154 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_66 = CxxAllocator::zero_init());
                basic_string_construct_155(digits, _first, _last, LvalueRef::bind(&mut __tmp_66))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_61(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*stream)))).as_ptr()
                as *const std_locale,
        )))
        .as_ptr() as *const std_numpunct_char_;
        {
            temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                digits = std::mem::replace(
                    &mut (*(temporary!(__tmp_67, {
                        let _separator: libc::c_char =
                            std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*marks)));
                        temporary!(
                            __tmp_68,
                            std_numpunct_char_::grouping(
                                LvalueRef::bind(&raw const (*marks)),
                                &raw mut __tmp_68,
                            )
                        );
                        __cpp2rust_group_152(
                            &raw mut __tmp_67,
                            LvalueRef::bind(&digits),
                            _separator,
                            LvalueRef::bind(&mut __tmp_68),
                        )
                    }))),
                    vec![0],
                );
            }
        };
        if (has_base) && ((radix) == (8_u32)) {
            {
                temporary!(__tmp_70: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_69: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut digits;
                        temporary!(
                            __tmp_69,
                            Constructor::construct(
                                &raw mut __tmp_69,
                                ((temporary!(
                                    __tmp_70 = RandomAccessIterator::Vec((digits).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_157(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_69),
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
            temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_71 = {
                        let mut __s = (prefix).clone();
                        __s.append_chars((digits).chars());
                        __s
                    }
                );
                let _prefix: usize = (prefix).len() - 1;
                __cpp2rust_put_156(
                    out,
                    LvalueRef::bind(stream),
                    fill,
                    LvalueRef::bind(&mut __tmp_71),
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
            operator_bitand_68(_a, 260 as std__Ios_Fmtflags)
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
        object!(text, CxxVector<libc::c_char>, |text| {
            temporary!(__tmp_72: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_72 = CxxAllocator::zero_init());
                throwing_vector_construct_158(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_72),
                )
            }
        });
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
        let kinds: *const std_ctype_char_ = (use_facet_59(LvalueRef::bind(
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
        let marks: *const std_numpunct_char_ = (use_facet_61(LvalueRef::bind(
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
                                __cpp2rust_group_152(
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
        return __cpp2rust_put_156(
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
            operator_bitand_68(_a, 260 as std__Ios_Fmtflags)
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
        object!(text, CxxVector<libc::c_char>, |text| {
            temporary!(__tmp_81: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_81 = CxxAllocator::zero_init());
                throwing_vector_construct_158(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_81),
                )
            }
        });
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
        let kinds: *const std_ctype_char_ = (use_facet_59(LvalueRef::bind(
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
        let marks: *const std_numpunct_char_ = (use_facet_61(LvalueRef::bind(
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
                                __cpp2rust_group_152(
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
        return __cpp2rust_put_156(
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
static mut table_147: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static table_147_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return !(std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this)));
    }
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_76(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_75(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_90: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_90 = make_error_code_63(std_io_errc_stream,)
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
                operator_bitor_76(_a, state)
            };
            std_basic_ios_char__std_char_traits_char__::clear(LvalueRef::bind(__object), _state)
        };
    }
    pub unsafe fn good(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return ((*this).__base.state_ as i32) == ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn fail(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_75(_a, {
                let _a: std__Ios_Iostate = 1 as std__Ios_Iostate;
                operator_bitor_76(_a, 4 as std__Ios_Iostate)
            })
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_75(_a, 1 as std__Ios_Iostate)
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
                &raw const (*((use_facet_59(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_77(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_75(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_77(LvalueRef::bind(_a), state)
        };
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
            operator_bitor_69(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_101)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_98)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_char__std_char_traits_char__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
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
    pub unsafe fn tie_15(
        this: LvalueRef<Self>,
        mut stream: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__,
    ) -> *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ {
        let this = this.as_ptr() as *mut std_basic_ios_wchar_t__std_char_traits_wchar_t__;
        let mut old: *mut std_basic_ostream_wchar_t__std_char_traits_wchar_t__ = (*this).tie_;
        (*this).tie_ = stream;
        return old;
    }
    unsafe fn constructor_2(this: *mut Self) {
        std_ios_base::constructor_2(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
            operator_bitor_69(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_101)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_98)
        };
    }
    unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_basic_ios_wchar_t__std_char_traits_wchar_t__>,
    ) {
        let _noexcept = ::libcc2rs::NoExcept::new();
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
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut std_basic_ostream_char__sentry;
        if ((({
            let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                &raw const (*(*(*this).stream_).__vbase_ptr).__base,
            ));
            operator_bitand_68(_a, 8192 as std__Ios_Fmtflags)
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
        );
    }
    pub unsafe fn operator_shl_3(
        this: LvalueRef<Self>,
        mut manipulator: Option<
            unsafe fn(
                LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
            ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
        >,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            ((manipulator).unwrap()(LvalueRef::bind(&mut (*this)))).as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_5(
        this: LvalueRef<Self>,
        mut manipulator: Option<unsafe fn(LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base>>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (manipulator).unwrap()(LvalueRef::bind(&mut (*(*this).__vbase_ptr).__base));
        return LvalueRef::bind(&mut (*this));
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
    pub unsafe fn operator_shl_16(
        this: LvalueRef<Self>,
        mut value: f64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_double(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn put(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        object!(
            ok,
            std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)))
        );
        if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                if {
                    temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_91 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , c , ) );
                        temporary!(__tmp_92 = char_traits_eof_120() as i32);
                        char_traits_eq_int_type_121(
                            LvalueRef::bind(&mut __tmp_91),
                            LvalueRef::bind(&mut __tmp_92),
                        )
                    }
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
                    operator_bitand_68(_a, 176 as std__Ios_Fmtflags)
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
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
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_93: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_94: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_93 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_94 = char_traits_eof_120() as i32);
                        char_traits_eq_int_type_121(
                            LvalueRef::bind(&mut __tmp_93),
                            LvalueRef::bind(&mut __tmp_94),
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
    unsafe fn __insert_37_double(
        this: LvalueRef<Self>,
        mut value: f64,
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
                    temporary!(__tmp_95: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_95 = {
                                let __object = &raw const ( * ((use_facet_60 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
                                let _stream: *mut std_ios_base = &mut (*(*this).__vbase_ptr).__base;
                                let _fill: libc::c_char =
                                    std_basic_ios_char__std_char_traits_char__::fill_19(
                                        LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                                    );
                                std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::put_7 ( LvalueRef::bind(__object) , out , LvalueRef ::bind ( _stream ) , _fill , value , )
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
                    temporary!(__tmp_96: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_96 = {
                                let __object = &raw const ( * ((use_facet_60 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostream_wchar_t__std_char_traits_wchar_t__::__VTABLE_0,
        ));
        std_basic_ios_wchar_t__std_char_traits_wchar_t__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            buffer,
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
pub unsafe fn operator_shl_159(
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
pub unsafe fn operator_shl_160(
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
            let _n: isize = (char_traits_length_161(text) as usize) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_29(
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
pub unsafe fn endl_162(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    return LvalueRef::bind(
        (std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
            &raw mut (*(({
                let __object = &raw mut (*out);
                let _c: libc::c_char = std_basic_ios_char__std_char_traits_char__::widen(
                    LvalueRef::bind(&raw const (*(*out).__vbase_ptr)),
                    '\n' as libc::c_char,
                );
                std_basic_ostream_char__std_char_traits_char__::put(LvalueRef::bind(__object), _c)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__)),
        )))
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_istream_char__sentry {
    ok_: bool,
}
impl std_basic_istream_char__sentry {
    pub unsafe fn constructor_1(
        this: *mut Self,
        stream: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
        mut keep_spaces: bool,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        (&raw mut (*this).ok_).write(false);
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        if std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        )) {
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                if !((std_basic_ios_char__std_char_traits_char__::tie_14(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                )))
                .is_null())
                {
                    std_basic_ostream_char__std_char_traits_char__::flush(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::tie_14(
                            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
                        )),
                    ));
                }
                if (!(keep_spaces))
                    && ((({
                        let _a: std__Ios_Fmtflags = std_ios_base::flags_4(LvalueRef::bind(
                            &raw const (*(*stream).__vbase_ptr).__base,
                        ));
                        operator_bitand_68(_a, 4096 as std__Ios_Fmtflags)
                    }) as i32)
                        != (((0) as std__Ios_Fmtflags) as i32))
                {
                    state = std_basic_istream_char__std_char_traits_char__::__skip_spaces(
                        LvalueRef::bind(&raw mut (*stream)),
                    );
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    std_basic_ios_char__std_char_traits_char__::__set_bad(LvalueRef::bind(
                        &raw mut (*(*stream).__vbase_ptr),
                    ));
                }
                _ => unreachable!(),
            };
        }
        if (std_basic_ios_char__std_char_traits_char__::good(LvalueRef::bind(
            &raw const (*(*stream).__vbase_ptr),
        ))) && ((state as i32) == ((0 as std__Ios_Iostate) as i32))
        {
            (*this).ok_ = true;
        } else {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                {
                    let _a: std__Ios_Iostate = state;
                    operator_bitor_76(_a, 4 as std__Ios_Iostate)
                },
            );
        }
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_istream_char__sentry;
        return (*this).ok_;
    }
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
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
    pub unsafe fn __is_end(mut c: i32) -> bool {
        return {
            temporary!(__tmp_97: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_97 = char_traits_eof_120() as i32);
                char_traits_eq_int_type_121(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_97))
            }
        };
    }
    pub unsafe fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let kinds: *const std_ctype_char_ = (use_facet_59(LvalueRef::bind(
            (std_ios_base::_M_getloc(LvalueRef::bind(&raw const (*(*this).__vbase_ptr).__base)))
                .as_ptr() as *const std_locale,
        )))
        .as_ptr() as *const std_ctype_char_;
        let mut c: i32 = std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
            &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                &raw const (*(*this).__vbase_ptr),
            ))),
        ));
        'loop_: while (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
            && (std_ctype_char_::is_2(
                LvalueRef::bind(&raw const (*kinds)),
                8192 as u16,
                char_traits_to_char_type_124(LvalueRef::bind(&c)) as libc::c_char,
            ))
        {
            c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr),
                ))),
            ));
        }
        return if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut eofbit_99)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_101)
        };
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istream_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).count_).write(0_isize);
        std_basic_ios_char__std_char_traits_char__::init(
            LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
            std::ptr::null_mut(),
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
    pub unsafe fn __get_line_42_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        text: LvalueRef<Vec<libc::c_char>>,
        mut delimiter: libc::c_char,
    ) {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let text = text.as_ptr() as *mut Vec<libc::c_char>;
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)), true)
        );
        if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            let mut extracted: bool = false;
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                {
                    (*text).clear();
                    (*text).push(0)
                };
                let mut c: i32 =
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ));
                'loop_: while {
                    temporary!(__tmp_98: libc::c_char = ZeroInitialization::zero_init());
                    (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
                        && (!({
                            temporary!(
                                __tmp_98 = char_traits_to_char_type_124(LvalueRef::bind(&c),)
                                    as libc::c_char
                            );
                            char_traits_eq_26(
                                LvalueRef::bind(&mut __tmp_98),
                                LvalueRef::bind(&delimiter),
                            )
                        }))
                } {
                    {
                        let mut __tmp_99 =
                            { char_traits_to_char_type_124(LvalueRef::bind(&c)) as libc::c_char };
                        (*text).pop();
                        (*text).push(__tmp_99);
                        (*text).push(0)
                    };
                    extracted = true;
                    c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ));
                }
                if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
                    state = 2 as std__Ios_Iostate;
                } else {
                    extracted = true;
                    std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ));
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
            if !(extracted) {
                {
                    let _a: *mut std__Ios_Iostate = &mut state;
                    operator_bitor_assign_77(LvalueRef::bind(_a), 4 as std__Ios_Iostate)
                };
            }
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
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
pub unsafe fn getline_163(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<libc::c_char>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    let text = text.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __object = &raw mut (*in_);
        let _delimiter: libc::c_char = std_basic_ios_char__std_char_traits_char__::widen(
            LvalueRef::bind(&raw const (*(*in_).__vbase_ptr)),
            '\n' as libc::c_char,
        );
        std_basic_istream_char__std_char_traits_char__::__get_line_42_class_std_basic_string_char_(
            LvalueRef::bind(__object),
            LvalueRef::bind(text),
            _delimiter,
        )
    };
    return LvalueRef::bind(in_);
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
static mut kWords_164: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (16_u64) == (0_u64) {
        1_u64
    } else {
        (((16_u64 as u64).wrapping_add(63_u64)) as u64).wrapping_div(64_u64)
    } as usize)
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, MoveAssignable)]
pub struct std_bitset_16__reference {
    set_: *mut std_bitset_16_,
    pos_: usize,
}
impl std_bitset_16__reference {
    pub unsafe fn operator_assign_1(
        this: LvalueRef<Self>,
        mut value: bool,
    ) -> LvalueRef<std_bitset_16__reference> {
        let this = this.as_ptr() as *mut std_bitset_16__reference;
        {
            let _pos: usize = (*this).pos_;
            std_bitset_16_::__assign(LvalueRef::bind(&raw mut (*(*this).set_)), _pos, value)
        };
        return LvalueRef::bind(&mut (*this));
    }
    unsafe fn constructor_2(this: *mut Self, mut set: *mut std_bitset_16_, mut pos: usize) {
        (&raw mut (*this).set_).write(set);
        (&raw mut (*this).pos_).write(pos);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_bitset_16_ {
    words_: [u64; 1],
}
impl std_bitset_16_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_index_20(
        this: LvalueRef<Self>,
        mut pos: usize,
    ) -> std_bitset_16__reference {
        let this = this.as_ptr() as *mut std_bitset_16_;
        return {
            let mut __v: std_bitset_16__reference = ZeroInitialization::zero_init();
            std_bitset_16__reference::constructor_2(&raw mut __v, this, pos);
            __v
        };
    }
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_bitset_16_;
        let mut count: usize = 0_usize;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (1 as usize) {
                'for_body: {
                    count =
                        (count).wrapping_add((((*this).words_[i]).count_ones() as i32) as usize);
                }
                i.prefix_inc();
            }
        }
        return count;
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_16_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
    pub unsafe fn __assign(this: LvalueRef<Self>, mut pos: usize, mut value: bool) {
        let this = this.as_ptr() as *mut std_bitset_16_;
        let mut mask: u64 = (1_u64) << ((pos).wrapping_rem(64_usize));
        if value {
            (*this).words_[(pos).wrapping_div(64_usize)] |= mask;
        } else {
            (*this).words_[(pos).wrapping_div(64_usize)] &= !mask;
        }
    }
    pub unsafe fn to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_bitset_16_;
        let mut str: Vec<libc::c_char> = vec![zero; (16_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (16_u64 as usize) {
                'for_body: {
                    if std_bitset_16_::__get(LvalueRef::bind(this), i) {
                        str[(((16_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
                            as usize] = one;
                    }
                }
                i.prefix_inc();
            }
        }
        __return.write(std::mem::replace(&mut str, vec![0]));
        return;
    }
}
impl Default for std_bitset_16_ {
    fn default() -> Self {
        unsafe { std_bitset_16_ { words_: [0_u64] } }
    }
}
pub unsafe fn operator_shl_165(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    set: LvalueRef<Const<std_bitset_16_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let set = set.as_ptr() as *const std_bitset_16_;
    let facet: *const std_ctype_char_ = {
        temporary!(__tmp_100: std_locale = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_100,
                std_ios_base::getloc(
                    LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base),
                    &raw mut __tmp_100,
                )
            );
            use_facet_59(LvalueRef::bind(&mut __tmp_100))
        })
        .as_ptr() as *const std_ctype_char_
    };
    return LvalueRef::bind({
        temporary!(__tmp_101: Vec<libc::c_char> = ZeroInitialization::zero_init());
        & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = os ; temporary!(__tmp_101,   { let __object = &raw const ( * set ) ; let _zero: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '0' as libc::c_char   , ) ; let _one: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '1' as libc::c_char   , ) ; std_bitset_16_::to_string_31_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(__object) , &raw mut __tmp_101 , _zero , _one , ) }   ); operator_shl_29 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_101 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_from_chars_result {
    pub ptr: *const libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn __charconv_digit_166(mut c: libc::c_char, mut base: i32) -> i32 {
    let mut digit: i32 = if ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32))
    {
        (c as i32) - (('0' as libc::c_char) as i32)
    } else {
        if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            ((c as i32) - (('a' as libc::c_char) as i32)) + (10)
        } else {
            if ((c as i32) >= (('A' as libc::c_char) as i32))
                && ((c as i32) <= (('Z' as libc::c_char) as i32))
            {
                ((c as i32) - (('A' as libc::c_char) as i32)) + (10)
            } else {
                base
            }
        }
    };
    return if (digit) < (base) { digit } else { -1_i32 };
}
pub unsafe fn __charconv_parse_167(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_skip_168(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut word: *const libc::c_char,
) -> *const libc::c_char {
    'loop_: while ((*word) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            if ((first) == (last)) || ((((*first) as i32) | (32)) != ((*word) as i32)) {
                return std::ptr::null();
            }
        }
        {
            word.prefix_inc();
            first.prefix_inc()
        };
    }
    return first;
}
pub unsafe fn __charconv_find_end_169(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut format: std_chars_format,
) -> *const libc::c_char {
    let mut p: *const libc::c_char = first;
    if ((p) != (last)) && (((*p) as i32) == (('-' as libc::c_char) as i32)) {
        p.prefix_inc();
    }
    {
        let mut infinity: *const libc::c_char = __charconv_skip_168(p, last, c"inf".as_ptr());
        if !(infinity).is_null() {
            let mut rest: *const libc::c_char =
                __charconv_skip_168(infinity, last, c"inity".as_ptr());
            return if !(rest).is_null() { rest } else { infinity };
        }
    }
    {
        let mut nan: *const libc::c_char = __charconv_skip_168(p, last, c"nan".as_ptr());
        if !(nan).is_null() {
            if ((nan) != (last)) && (((*nan) as i32) == (('(' as libc::c_char) as i32)) {
                p = nan.offset((1) as isize);
                'loop_: while (p) != (last) {
                    'for_body: {
                        if ((*p) as i32) == ((')' as libc::c_char) as i32) {
                            return p.offset((1) as isize);
                        }
                        if (((*p) as i32) != (('_' as libc::c_char) as i32))
                            && ((__charconv_digit_166(*p, 36)) < (0))
                        {
                            break 'loop_;
                        }
                    }
                    p.prefix_inc();
                }
            }
            return nan;
        }
    }
    let mut base: i32 = if (format) == (std_chars_format_hex) {
        16
    } else {
        10
    };
    let mut digits: i32 = 0;
    {
        let mut point: bool = false;
        'loop_: while (p) != (last) {
            'for_body: {
                if (((*p) as i32) == (('.' as libc::c_char) as i32)) && (!(point)) {
                    point = true;
                } else if (__charconv_digit_166(*p, base)) >= (0) {
                    digits.prefix_inc();
                } else {
                    break 'loop_;
                }
            }
            p.prefix_inc();
        }
    }
    if (digits) == (0) {
        return first;
    }
    if (format) == (std_chars_format_fixed) {
        return p;
    }
    let mut end: *const libc::c_char = if (format) == (std_chars_format_scientific) {
        first
    } else {
        p
    };
    if ((p) != (last))
        && ((((*p) as i32) | (32))
            == ((if (base) == (16) {
                'p' as libc::c_char
            } else {
                'e' as libc::c_char
            }) as i32))
    {
        p.prefix_inc();
        if ((p) != (last))
            && ((((*p) as i32) == (('+' as libc::c_char) as i32))
                || (((*p) as i32) == (('-' as libc::c_char) as i32)))
        {
            p.prefix_inc();
        }
        'loop_: while ((p) != (last))
            && (((*p) as i32) >= (('0' as libc::c_char) as i32))
            && (((*p) as i32) <= (('9' as libc::c_char) as i32))
        {
            'for_body: {
                end = p.offset((1) as isize);
            }
            p.prefix_inc();
        }
    }
    return end;
}
pub unsafe fn __charconv_from_chars_170(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    let mut end: *const libc::c_char = __charconv_find_end_169(first, last, format);
    if (end) == (first) {
        return std_from_chars_result {
            ptr: first,
            ec: std_errc_invalid_argument,
        };
    }
    let mut text: *mut libc::c_char = Box::leak(
        (0..checked_array_size_171(
            ((((end as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
                + (3_i64)) as usize,
        ))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    let mut size: i32 = 0;
    let mut p: *const libc::c_char = first;
    if ((*p) as i32) == (('-' as libc::c_char) as i32) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    if ((format) == (std_chars_format_hex))
        && ((((*p) as i32) == (('.' as libc::c_char) as i32))
            || ((__charconv_digit_166(*p, 16)) >= (0)))
    {
        (*text.offset((size.postfix_inc()) as isize)) = '0' as libc::c_char;
        (*text.offset((size.postfix_inc()) as isize)) = 'x' as libc::c_char;
    }
    'loop_: while (p) != (end) {
        (*text.offset((size.postfix_inc()) as isize)) = *p.postfix_inc();
    }
    (*text.offset((size) as isize)) = '\0' as libc::c_char;
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut rounding: i32 = libcc2rs::fegetround();
    if (rounding) != (0) {
        libcc2rs::fesetround(0);
    }
    let mut result: f64 = __charconv_parse_167((text).cast_const(), std::ptr::null_mut(), 0_f64);
    if (rounding) != (0) {
        libcc2rs::fesetround(rounding);
    }
    let mut out_of_range: bool = ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        && (((result).is_infinite()) || ((result) == (0_f64)));
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    {
        let __p = text;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                    / ::std::mem::size_of::<libc::c_char>(),
            )))
        }
    };
    if out_of_range {
        return std_from_chars_result {
            ptr: end,
            ec: std_errc_result_out_of_range,
        };
    }
    (*value) = result;
    return std_from_chars_result {
        ptr: end,
        ec: 0_i32,
    };
}
pub unsafe fn from_chars_172(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    value: LvalueRef<f64>,
    mut format: std_chars_format,
) -> std_from_chars_result {
    let value = value.as_ptr() as *mut f64;
    return __charconv_from_chars_170(first, last, LvalueRef::bind(value), format);
}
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).data_));
            }
        });
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).buffer_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        Constructor::construct(&raw mut (*this).data_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).data_));
            }
        });
        basic_string_get_allocator_173(&raw mut (*this).allocator_, LvalueRef::bind(text));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
            }
        });
        {
            let _chars: *const libc::c_char = (*text).as_ptr();
            let _n: usize = (*text).len() - 1;
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        };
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
            return char_traits_eof_120() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_120() as i32;
        }
        return char_traits_to_int_type_122(LvalueRef::bind(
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
            return char_traits_eof_120() as i32;
        }
        if {
            temporary!(__tmp_102: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_102 = char_traits_eof_120() as i32);
                char_traits_eq_int_type_121(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_102))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_174(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_103: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_103 = char_traits_to_char_type_124(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_26(
                    LvalueRef::bind(&mut __tmp_103),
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
            return char_traits_eof_120() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_124(LvalueRef::bind(&c)) as libc::c_char;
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
            return char_traits_eof_120() as i32;
        }
        if {
            temporary!(__tmp_104: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_104 = char_traits_eof_120() as i32);
                char_traits_eq_int_type_121(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_104))
            }
        } {
            return char_traits_not_eof_174(LvalueRef::bind(&c)) as i32;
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
                    temporary!(__tmp_105: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_105 = (*this).buffer_)).bind_parameter_object(),
                        (&mut ((*this).buffer_.offset(((*this).size_) as isize)))
                            .bind_parameter_object(),
                    )
                };
                (*this).buffer_ = std::ptr::null_mut();
            }
            ({
                let _self_: *mut CxxVector<libc::c_char> = &mut (*this).data_;
                let _n: usize = if (((*this).data_).size()) < (256_usize) {
                    512_usize
                } else {
                    (2_usize).wrapping_mul(((*this).data_).size())
                };
                throwing_vector_resize_175(LvalueRef::bind(_self_), _n)
            });
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                read,
                written,
            );
        }
        (*std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_124(LvalueRef::bind(&c)) as libc::c_char;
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
            operator_bitand_73(_a, bit)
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
    unsafe fn __set(this: LvalueRef<Self>, mut chars: *const libc::c_char, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        object!(data, CxxVector<libc::c_char>, |data| {
            temporary!(__tmp_106: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_106 = CxxAllocator::zero_init());
                throwing_vector_construct_158(
                    data,
                    if (n) < (1_usize) { 1_usize } else { n },
                    LvalueRef::bind(&mut __tmp_106),
                )
            }
        });
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(data).element(i)) = *chars.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
        Swappable::swap(
            (&mut (*this).data_).bind_lvalue(),
            (&mut data).bind_lvalue(),
        );
        (*this).buffer_ = std::ptr::null_mut();
        (*this).size_ = n;
        {
            let __object = this;
            let _written: usize =
                if std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__is(
                    (*this).mode_,
                    {
                        let _a: std__Ios_Openmode = 2 as std__Ios_Openmode;
                        operator_bitor_74(_a, 1 as std__Ios_Openmode)
                    },
                ) {
                    n
                } else {
                    0_usize
                };
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(__object),
                0_usize,
                _written,
            )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_istream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1119basic_istringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
                >()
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
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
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
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_istringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_3_base(this, true, text, mode)
    }
    pub unsafe fn constructor_3_base(
        this: *mut Self,
        __complete: bool,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
        mut mode: std__Ios_Openmode,
    ) {
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_3(
            &raw mut (*this).buffer_,
            LvalueRef::bind(text),
            {
                let _a: std__Ios_Openmode = mode;
                operator_bitor_74(_a, 8 as std__Ios_Openmode)
            },
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
            }
        });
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
}
impl Destructible for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_istringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
            }
        });
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            &raw mut (*this).buffer_,
            16 as std__Ios_Openmode,
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
            }
        });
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_set_width {
    pub width: i32,
}
impl std___cpp2rust_set_width {
    pub unsafe fn apply(this: LvalueRef<Const<Self>>, stream: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *const std___cpp2rust_set_width;
        let stream = stream.as_ptr() as *mut std_ios_base;
        std_ios_base::width_12(LvalueRef::bind(&raw mut (*stream)), (*this).width as isize);
    }
}
pub unsafe fn operator_shl_176(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_width>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std___cpp2rust_set_width;
    std___cpp2rust_set_width::apply(
        LvalueRef::bind(&raw const (*value)),
        LvalueRef::bind(&mut (*(*stream).__vbase_ptr).__base),
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn setw_177(mut width: i32) -> std___cpp2rust_set_width {
    return std___cpp2rust_set_width { width: width };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_set_precision {
    pub precision: i32,
}
impl std___cpp2rust_set_precision {
    pub unsafe fn apply(this: LvalueRef<Const<Self>>, stream: LvalueRef<std_ios_base>) {
        let this = this.as_ptr() as *const std___cpp2rust_set_precision;
        let stream = stream.as_ptr() as *mut std_ios_base;
        std_ios_base::precision_10(
            LvalueRef::bind(&raw mut (*stream)),
            (*this).precision as isize,
        );
    }
}
pub unsafe fn operator_shl_178(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_precision>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std___cpp2rust_set_precision;
    std___cpp2rust_set_precision::apply(
        LvalueRef::bind(&raw const (*value)),
        LvalueRef::bind(&mut (*(*stream).__vbase_ptr).__base),
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn setprecision_179(mut precision: i32) -> std___cpp2rust_set_precision {
    return std___cpp2rust_set_precision {
        precision: precision,
    };
}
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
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
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_stdio_buffer_char_::__VTABLE_0));
        (&raw mut (*this).file_).write((*_a0).file_);
        (&raw mut (*this).last_).write((*_a0).last_);
    }
}
pub static mut __cpp2rust_cout_buffer_180: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_180),
            ))
        });
        __static
    }
});
pub static mut cout_182: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_180,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_182),
                ))
            });
            __static
        }
    });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const (Vec<libc::c_char>, u32);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_char__Op_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_char__Op_ {
    pub unsafe fn key(
        value: LvalueRef<Const<(libc::c_char, Op)>>,
    ) -> LvalueRef<Const<libc::c_char>> {
        let value = value.as_ptr() as *const (libc::c_char, Op);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___
{
    pub __node_:
        *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
    pub __allocator_: *mut CxxAllocator<(Vec<libc::c_char>, u32)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, u32)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__,
    pub __allocator_: *mut CxxAllocator<(libc::c_char, Op)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(libc::c_char, Op)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(libc::c_char, Op)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__  = ( * this ) . __node_ ; __cpp2rust_delete_11 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int____std_pair_const_std_basic_string_char___unsigned_int___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_char__Op___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op____ { position : <std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_char__Op____std_pair_const_char__Op___std_allocator_std_pair_const_char__Op___ >::default() , } } } }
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_1(
        this: *mut Self,
        args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        args_1: RvalueRef<u64>,
    ) {
        let args_0 = args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
        let args_1 = args_1.as_ptr() as *mut u64;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        pair_construct_183(
            &raw mut (*this).value,
            LvalueRef::bind(args_0),
            RvalueRef::bind(args_1),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_2(
        this: *mut Self,
        args: LvalueRef<Const<(Vec<libc::c_char>, u32)>>,
    ) {
        let args = args.as_ptr() as *const (Vec<libc::c_char>, u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, u32)>) {
        let args = args.as_ptr() as *mut (Vec<libc::c_char>, u32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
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
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: (Vec<libc::c_char>, u32),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__;
        (&raw mut (*this).__base).write((*_a0).__base);
        move_keyed_pair(&raw mut (*this).value, (&mut (*_a0).value).bind_rvalue());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
            }
        });
    }
}
pub unsafe fn __cpp2rust_tree_next_184(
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
pub unsafe fn __cpp2rust_tree_previous_185(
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
pub unsafe fn __cpp2rust_tree_replace_186(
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
pub unsafe fn __cpp2rust_tree_rotate_left_187(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_186(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_188(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_186(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_189(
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
                __cpp2rust_tree_rotate_left_187(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_188(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_188(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_187(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<(Vec<libc::c_char>, u32)> {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) ;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, u32) {
        let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        return &mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__,
            __base
        )
            as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__))
            .value as *mut (Vec<libc::c_char>, u32);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_,
    > {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        (*this).__link_ = __cpp2rust_tree_next_184((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ =   * this   ;
        (*this).__link_ = __cpp2rust_tree_next_184((*this).__link_);
        return old;
    }
}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, u32);
    type Pointer = *mut (Vec<libc::c_char>, u32);
    type Reference = LvalueRef<(Vec<libc::c_char>, u32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { __link_ : std::ptr::null_mut() , }
        }
    }
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
    ) {
        let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ {}
impl IteratorTraits
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, u32);
    type Pointer = *const (Vec<libc::c_char>, u32);
    type Reference = LvalueRef<Const<(Vec<libc::c_char>, u32)>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_190(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_191(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  ;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, u32)>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_void_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_13 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_15 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_107: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = & position ; temporary!(__tmp_107 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_191 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_107 ) , ) }   } { 'for_body: { { temporary!(__tmp_108: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_108 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___unsigned_int_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, u32) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_185 ( parent , ) ;
} return if std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_189 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; { return { temporary!(__tmp_109: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_109, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_109 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___unsigned_int__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn emplace_45_class_std_basic_string_view_char__ref_unsigned_long ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u64 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u64  ;   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__  = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__new_77_class_std_basic_string_view_char__ref_unsigned_long ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__insert_node ( LvalueRef::bind(__object) , __return , _node , ) }   ;
return ;
;
} pub unsafe fn find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__find_83_class_std_basic_string_view_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __new_77_class_std_basic_string_view_char__ref_unsigned_long ( this: LvalueRef<Const<Self>> , args_0: LvalueRef<std_basic_string_view_char__std_char_traits_char__ >, args_1: RvalueRef<u64 >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args_0 =  args_0.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__  ; let args_1 =  args_1.as_ptr() as *mut u64  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___unsigned_int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, u32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, u32)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___unsigned_int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, u32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char___unsigned_int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, u32)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_view_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let key =  key.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__lower_bound_81_class_std_basic_string_view_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, u32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, u32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_19 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_map_std_basic_string_char___unsigned_int__std_less_void___value_compare {
    compare_: std_less_void_,
}
impl std_map_std_basic_string_char___unsigned_int__std_less_void___value_compare {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_ , }
impl std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___  ; std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_double__std_vector_double__std_allocator_double___ {
    c: CxxVector<f64>,
}
impl std_stack_double__std_vector_double__std_allocator_double___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).c, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
    }
    pub unsafe fn top_11(this: LvalueRef<Self>) -> LvalueRef<f64> {
        let this =
            this.as_ptr() as *mut std_stack_double__std_vector_double__std_allocator_double___;
        return LvalueRef::bind(&mut *((*this).c).back());
    }
    pub unsafe fn push_13(this: LvalueRef<Self>, value: LvalueRef<Const<f64>>) {
        let this =
            this.as_ptr() as *mut std_stack_double__std_vector_double__std_allocator_double___;
        let value = value.as_ptr() as *const f64;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), *value);
    }
    pub unsafe fn push_14(this: LvalueRef<Self>, value: RvalueRef<f64>) {
        let this =
            this.as_ptr() as *mut std_stack_double__std_vector_double__std_allocator_double___;
        let value = value.as_ptr() as *mut f64;
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), *value);
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_stack_double__std_vector_double__std_allocator_double___;
        CxxVector::pop_back((&mut (*this).c).bind_lvalue());
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        _a0: RvalueRef<std_stack_double__std_vector_double__std_allocator_double___>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_stack_double__std_vector_double__std_allocator_double___;
        Constructor::construct(&raw mut (*this).c, ((&mut (*_a0).c).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).c));
            }
        });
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
impl std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<(libc::c_char, Op)>>) {
        let args = args.as_ptr() as *const (libc::c_char, Op);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(libc::c_char, Op)>) {
        let args = args.as_ptr() as *mut (libc::c_char, Op);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(libc::c_char, Op)>) {
        let args = args.as_ptr() as *mut (libc::c_char, Op);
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
pub struct std___cpp2rust_hash_node_std_pair_const_char__Op__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (libc::c_char, Op),
}
pub unsafe fn __cpp2rust_next_bucket_count_192(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_193))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_194))[(first).wrapping_add(half)]
            as usize)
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_194))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(libc::c_char, Op)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_char__Op__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_char__Op__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, Op);
    type Pointer = *mut (libc::c_char, Op);
    type Reference = LvalueRef<(libc::c_char, Op)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_char__Op___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_char__Op___true_ {}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_char__Op___true_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, Op);
    type Pointer = *const (libc::c_char, Op);
    type Reference = LvalueRef<Const<(libc::c_char, Op)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_ne_195(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___false_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, Op);
    type Pointer = *mut (libc::c_char, Op);
    type Reference = LvalueRef<(libc::c_char, Op)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_char__Op___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_char__Op___true_ {
    type DifferenceType = isize;
    type ValueType = (libc::c_char, Op);
    type Pointer = *const (libc::c_char, Op);
    type Reference = LvalueRef<Const<(libc::c_char, Op)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_char_,
    equal_: std_equal_to_char_,
    allocator_: CxxAllocator<(libc::c_char, Op)>,
}
impl std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ { pub unsafe fn constructor_9(this: *mut Self, values: ParameterObject<CxxInitializerList<(libc::c_char, Op)> >, mut buckets: usize , hash: LvalueRef<Const<std_hash_char_ >>, equal: LvalueRef<Const<std_equal_to_char_ >>, allocator: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)> >>, ) { let values =  values.as_ptr() as *mut CxxInitializerList<(libc::c_char, Op)>  ; let hash =  hash.as_ptr() as *const std_hash_char_  ; let equal =  equal.as_ptr() as *const std_equal_to_char_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let _first: *const (libc::c_char, Op)  = (  * values   ).begin() ; let _last: *const (libc::c_char, Op)  = (  * values   ).end() ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__insert_all_80_const_struct_std_pair_const_char__enum_Op__ptr ( LvalueRef::bind(this ) , _first , _last , buckets , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn insert_41 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_, bool) , value: LvalueRef<Const<(libc::c_char, Op) >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let value =  value.as_ptr() as *const (libc::c_char, Op)  ; { let mut code : usize = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_char__Op_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const libc::c_char )   , ) ;
;
;
{ let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__find_91_char ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__Op_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const libc::c_char   ) , code , ) ;
;
;
if ! ( node ).is_null() { __return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__  = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__new_77_const_struct_std_pair_const_char__enum_Op__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__attach ( LvalueRef::bind(__object) , _node , code , std::ptr::null_mut() , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; __cpp2rust_delete_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if   { let _a: *const CxxAllocator<(libc::c_char, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(libc::c_char, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_110: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = & position ; temporary!(__tmp_110 = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_195 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_110 ) , ) }   } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_char__Op__  = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__new_77_struct_std_pair_const_char__enum_Op_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (libc::c_char, Op) ) ) ) , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<libc::c_char >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__Op_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *const std___cpp2rust_hash_node_std_pair_const_char__Op__ ) ) . value ) , ) ).as_ptr() as *const libc::c_char   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *const std___cpp2rust_hash_node_std_pair_const_char__Op__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_192 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let mut code : usize = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_char__Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const libc::c_char )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__find_91_char ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_char__Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const libc::c_char   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
( * this ) . buckets_ = Box::leak((0..checked_array_size_196 ( count , ) ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut std___cpp2rust_hash_link ]>>()) .as_mut_ptr() ;
( * this ) . bucket_count_ = count ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( count )   { 'for_body: { ( * ( * this ) . buckets_ . offset ( ( i ) as isize ) ) = std::ptr::null_mut() ;
} i .prefix_inc() ;
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__Op__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__new_77_struct_std_pair_const_char__enum_Op__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_77_const_struct_std_pair_const_char__enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(libc::c_char, Op) >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let args =  args.as_ptr() as *const (libc::c_char, Op)  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_char__enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(libc::c_char, Op) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let args =  args.as_ptr() as *mut (libc::c_char, Op)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_char__enum_Op_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(libc::c_char, Op) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let args =  args.as_ptr() as *mut (libc::c_char, Op)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __insert_all_80_const_struct_std_pair_const_char__enum_Op__ptr ( this: LvalueRef<Self> , mut first : *const (libc::c_char, Op) , mut last : *const (libc::c_char, Op) , mut buckets : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; { } ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(__object) , _count , ) } ) ;
'loop_: while   ( first ) != ( last )   { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_, bool)  = ZeroInitialization::zero_init(); std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::insert_41 ( LvalueRef::bind(this ) , &raw mut __v , LvalueRef ::bind ( & ( * first ) ) , ) ;
} ;
first .prefix_inc() ;
} } unsafe fn __find_91_char ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let key =  key.as_ptr() as *const libc::c_char  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_char__Op__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_char__Op__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const libc::c_char   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(libc::c_char, Op)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(libc::c_char, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(libc::c_char, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(libc::c_char, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(libc::c_char, Op)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(libc::c_char, Op)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_193: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_194: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ { pub __base : std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_ , }
impl std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ { pub unsafe fn at_6 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<Const<Op >> { let this =  this.as_ptr() as *const std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___  ; let key =  key.as_ptr() as *const libc::c_char  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_char__Op__ =   { let __object = &raw const ( * this ) . __base ; let _key: *const libc::c_char  = key ; let _code: usize  = std_hash_char_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::__find_91_char ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   ;
;
;
if ( node ).is_null() { throwing___throw_out_of_range_24 ( c"unordered_map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_13(this: *mut Self, __a0: ParameterObject<CxxInitializerList<(libc::c_char, Op)> >, mut __a1: usize , __a2: LvalueRef<Const<std_hash_char_ >>, __a3: LvalueRef<Const<std_equal_to_char_ >>, __a4: LvalueRef<Const<CxxAllocator<(libc::c_char, Op)> >>, ) { let __a0 =  __a0.as_ptr() as *mut CxxInitializerList<(libc::c_char, Op)>  ; let __a2 =  __a2.as_ptr() as *const std_hash_char_  ; let __a3 =  __a3.as_ptr() as *const std_equal_to_char_  ; let __a4 =  __a4.as_ptr() as *const CxxAllocator<(libc::c_char, Op)>  ; std___cpp2rust_hash_table_char__std_pair_const_char__Op___std___cpp2rust_key_of_map_char__Op___std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op____true_::constructor_9(&raw mut (*this).__base, ParameterObject::bind(__a0) , __a1 , LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 ), LvalueRef::bind(__a4 )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } }
pub type Op = u8;
pub const Op_push: Op = 0;
pub const Op_add: Op = 1;
pub const Op_sub: Op = 2;
pub const Op_mul: Op = 3;
pub const Op_div: Op = 4;
pub const Op_pow: Op = 5;
pub const Op_neg: Op = 6;
pub const Op_load: Op = 7;
pub const Op_store: Op = 8;
pub const Op_call: Op = 9;
pub const Op_halt: Op = 10;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct anon_198 {
    pub fn_: u16,
    pub argc: u16,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union anon_197 {
    pub number: f64,
    pub slot: u32,
    pub target: anon_198,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Instr {
    pub op: Op,
    pub anon_197: anon_197,
}
impl Instr {
    pub unsafe fn with(mut n: f64) -> Instr {
        let mut i: Instr = <Instr>::default();
        i.op = Op_push;
        i.anon_197.number = n;
        return i;
    }
    pub unsafe fn on(mut op: Op, mut s: u32) -> Instr {
        let mut i: Instr = <Instr>::default();
        i.op = op;
        i.anon_197.slot = s;
        return i;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct SyntaxError {
    pub __base: std_runtime_error,
    pub where_: usize,
}
impl SyntaxError {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<SyntaxError>(c"11SyntaxError"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, SyntaxError, __base.__base) as *mut SyntaxError;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<SyntaxError>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, SyntaxError, __base.__base) as *mut SyntaxError;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, SyntaxError, __base.__base) as *mut SyntaxError;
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
impl SyntaxError {
    unsafe fn delete_virtual(__p: *mut SyntaxError) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl SyntaxError {
    unsafe fn destroy_virtual(this: LvalueRef<SyntaxError>) {
        let __p = this.as_ptr() as *mut SyntaxError;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl SyntaxError {
    pub unsafe fn constructor_1(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        mut where_: usize,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_112: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_111 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c" at ".as_ptr(),
                                (0..).position(|i| *(c" at ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_112 = u64::format_into(
                                    where_ as u64,
                                    &mut std::fmt::NumBuffer::new()
                                )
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&SyntaxError::__VTABLE_0));
        (&raw mut (*this).where_).write(where_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<SyntaxError>>) {
        let _a0 = _a0.as_ptr() as *const SyntaxError;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&SyntaxError::__VTABLE_0));
        (&raw mut (*this).where_).write((*_a0).where_);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<SyntaxError>) {
        let _a0 = _a0.as_ptr() as *mut SyntaxError;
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
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&SyntaxError::__VTABLE_0));
        (&raw mut (*this).where_).write((*_a0).where_);
    }
}
pub type Token_Kind = u32;
pub const Token_Kind_number: Token_Kind = 0;
pub const Token_Kind_name: Token_Kind = 1;
pub const Token_Kind_op: Token_Kind = 2;
pub const Token_Kind_end: Token_Kind = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Token {
    pub kind: Token_Kind,
    pub text: std_basic_string_view_char__std_char_traits_char__,
    pub value: f64,
    pub pos: usize,
}
impl Token {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Token {
    fn default() -> Self {
        unsafe {
            Token {
                kind: 0_u32,
                text: <std_basic_string_view_char__std_char_traits_char__>::default(),
                value: 0_f64,
                pos: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Lexer {
    src_: std_basic_string_view_char__std_char_traits_char__,
    pos_: usize,
}
impl Lexer {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) {
        (&raw mut (*this).src_).write(s);
        (&raw mut (*this).pos_).write(0_usize);
    }
    pub unsafe fn next(this: LvalueRef<Self>) -> Token {
        let this = this.as_ptr() as *mut Lexer;
        'loop_: while (((*this).pos_)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*this).src_,
            ))))
            && (libcc2rs::ctype::isspace(
                ((*(({
                    let _pos: usize = (*this).pos_;
                    std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(&raw const (*this).src_),
                        _pos,
                    )
                })
                .as_ptr() as *const libc::c_char)) as u8) as i32,
            ) != 0)
        {
            (*this).pos_.prefix_inc();
        }
        let mut start: usize = (*this).pos_;
        if ((*this).pos_)
            == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*this).src_,
            )))
        {
            return Token {
                kind: Token_Kind_end,
                text: <std_basic_string_view_char__std_char_traits_char__>::default(),
                value: 0_f64,
                pos: start,
            };
        }
        let mut c: libc::c_char = *(({
            let _pos: usize = (*this).pos_;
            std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(&raw const (*this).src_),
                _pos,
            )
        })
        .as_ptr() as *const libc::c_char);
        if (libcc2rs::ctype::isdigit((c as u8) as i32) != 0)
            || ((c as i32) == (('.' as libc::c_char) as i32))
        {
            let mut v: f64 = 0_f64;
            let mut __decomp_199: std_from_chars_result = {
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const (*this).src_,
                    ))
                    .offset(((*this).pos_) as isize);
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                        &raw const (*this).src_,
                    ))
                    .offset(
                        (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            &raw const (*this).src_,
                        ))) as isize,
                    );
                from_chars_172(
                    _first,
                    _last,
                    LvalueRef::bind(&mut v),
                    std_chars_format_general,
                )
            };
            if (__decomp_199.ec) != (0_i32) {
                {
                    temporary!(__tmp_113: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut SyntaxError =
                                Box::leak(Box::new(<SyntaxError>::zero_init()));
                            SyntaxError::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_113 = std::slice::from_raw_parts(
                                        c"bad number".as_ptr(),
                                        (0..)
                                            .take_while(|&i| *(c"bad number".as_ptr()).add(i) != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                                start,
                            );
                            __p
                        },
                        "SyntaxError",
                        [
                            ("11SyntaxError", |__p| Box::new(__p)),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
            (*this).pos_ = (((__decomp_199.ptr as usize)
                .wrapping_sub(std_basic_string_view_char__std_char_traits_char__::data(
                    LvalueRef::bind(&raw const (*this).src_),
                ) as usize)
                .cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            return Token {
                kind: Token_Kind_number,
                text: ({
                    let _pos: usize = start;
                    let _n: usize = ((*this).pos_).wrapping_sub(start);
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(&raw const (*this).src_),
                        _pos,
                        _n,
                    )
                }),
                value: v,
                pos: start,
            };
        }
        if libcc2rs::ctype::isalpha((c as u8) as i32) != 0 {
            'loop_: while (((*this).pos_)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*this).src_,
                ))))
                && (libcc2rs::ctype::isalnum(
                    ((*(({
                        let _pos: usize = (*this).pos_;
                        std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(&raw const (*this).src_),
                            _pos,
                        )
                    })
                    .as_ptr() as *const libc::c_char)) as u8) as i32,
                ) != 0)
            {
                (*this).pos_.prefix_inc();
            }
            return Token {
                kind: Token_Kind_name,
                text: ({
                    let _pos: usize = start;
                    let _n: usize = ((*this).pos_).wrapping_sub(start);
                    std_basic_string_view_char__std_char_traits_char__::substr(
                        LvalueRef::bind(&raw const (*this).src_),
                        _pos,
                        _n,
                    )
                }),
                value: 0_f64,
                pos: start,
            };
        }
        if {
            temporary!(__tmp_114: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            (std_basic_string_view_char__std_char_traits_char__::find_44(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_114 = operator_literal_sv_30(c"+-*/^()=,".as_ptr(), 9_usize,)
                    ))),
                ),
                c,
                0_usize,
            )) == (18446744073709551615 as usize)
        } {
            {
                temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut SyntaxError = Box::leak(Box::new(<SyntaxError>::zero_init()));
                        SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_115 = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __v: Vec<libc::c_char> =
                                                ZeroInitialization::zero_init();
                                            literal_s_200(
                                                &raw mut __v,
                                                c"unexpected \'".as_ptr(),
                                                12_usize,
                                            );
                                            __v
                                        };
                                        __s.append_chars(&[c]);
                                        __s
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c"\'".as_ptr(),
                                        (0..).position(|i| *(c"\'".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            )),
                            start,
                        );
                        __p
                    },
                    "SyntaxError",
                    [
                        ("11SyntaxError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        return Token {
            kind: Token_Kind_op,
            text: ({
                let __object = &raw const (*this).src_;
                let _pos: usize = (*this).pos_.postfix_inc();
                std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(__object),
                    _pos,
                    1_usize,
                )
            }),
            value: 0_f64,
            pos: start,
        };
    }
}
static mut functions_201: std::cell::LazyCell<
    [(
        std_basic_string_view_char__std_char_traits_char__,
        Option<unsafe fn(*const f64, i32) -> f64>,
    ); 3],
> = std::cell::LazyCell::new(|| unsafe {
    [
        (
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"sqrt".as_ptr(),
                );
                __v
            },
            Some(|mut a: *const f64, mut _a1: i32| -> f64 {
                unsafe {
                    return (*a.offset((0) as isize)).sqrt();
                }
            }),
        ),
        (
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"max".as_ptr(),
                );
                __v
            },
            Some(|mut a: *const f64, mut n: i32| -> f64 {
                unsafe {
                    let mut m: f64 = *a.offset((0) as isize);
                    {
                        let mut i: i32 = 1;
                        'loop_: while (i) < (n) {
                            'for_body: {
                                m = if (*a.offset((i) as isize)) > (m) {
                                    *a.offset((i) as isize)
                                } else {
                                    m
                                };
                            }
                            i.prefix_inc();
                        }
                    }
                    return m;
                }
            }),
        ),
        (
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"hypot".as_ptr(),
                );
                __v
            },
            Some(|mut a: *const f64, mut _a1: i32| -> f64 {
                unsafe {
                    return (*a.offset((0) as isize)).hypot(*a.offset((1) as isize));
                }
            }),
        ),
    ]
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct Machine_Compiler {
    pub m: *mut Machine,
    pub lex: Lexer,
    pub tok: Token,
    pub code: CxxVector<Instr>,
}
impl Machine_Compiler {
    pub unsafe fn constructor_1(
        this: *mut Self,
        m: LvalueRef<Machine>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) {
        let m = m.as_ptr() as *mut Machine;
        (&raw mut (*this).m).write(m);
        Lexer::constructor_1(&raw mut (*this).lex, s);
        (&raw mut (*this).tok).write(Lexer::next(LvalueRef::bind(&raw mut (*this).lex)));
        Constructor::construct(&raw mut (*this).code, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).code));
            }
        });
    }
    pub unsafe fn accept(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut Machine_Compiler;
        if (((*this).tok.kind as i32) != (Token_Kind_op as i32))
            || (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                LvalueRef::bind(&raw const (*this).tok.text),
                0_usize,
            ))
            .as_ptr() as *const libc::c_char)) as i32)
                != (c as i32))
        {
            return false;
        }
        (*this).tok = Lexer::next(LvalueRef::bind(&raw mut (*this).lex));
        return true;
    }
    pub unsafe fn expect(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut Machine_Compiler;
        if !(Machine_Compiler::accept(LvalueRef::bind(this), c)) {
            {
                temporary!(__tmp_116: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut SyntaxError = Box::leak(Box::new(<SyntaxError>::zero_init()));
                        SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_116 = {
                                    let mut __s = {
                                        let mut __s = {
                                            let mut __v: Vec<libc::c_char> =
                                                ZeroInitialization::zero_init();
                                            literal_s_200(
                                                &raw mut __v,
                                                c"expected \'".as_ptr(),
                                                10_usize,
                                            );
                                            __v
                                        };
                                        __s.append_chars(&[c]);
                                        __s
                                    };
                                    __s.append_chars(&['\'' as libc::c_char]);
                                    __s
                                }
                            )),
                            (*this).tok.pos,
                        );
                        __p
                    },
                    "SyntaxError",
                    [
                        ("11SyntaxError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
    }
    pub unsafe fn precedence(t: LvalueRef<Const<Token>>) -> i32 {
        let t = t.as_ptr() as *const Token;
        if ((*t).kind as i32) != (Token_Kind_op as i32) {
            return 0;
        }
        'switch: {
            match {
                (*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*t).text),
                    0_usize,
                ))
                .as_ptr() as *const libc::c_char)) as i32
            } {
                __v if __v == (('+' as libc::c_char) as i32)
                    || __v == (('-' as libc::c_char) as i32) =>
                {
                    return 1;
                }
                __v if __v == (('*' as libc::c_char) as i32)
                    || __v == (('/' as libc::c_char) as i32) =>
                {
                    return 2;
                }
                __v if __v == (('^' as libc::c_char) as i32) => {
                    return 3;
                }
                _ => {
                    return 0;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn expression(this: LvalueRef<Self>, mut min: i32) {
        let this = this.as_ptr() as *mut Machine_Compiler;
        Machine_Compiler::unary(LvalueRef::bind(this));
        {
            let mut p: i32 = 0_i32;
            'loop_: while ({
                p = Machine_Compiler::precedence(LvalueRef::bind(&(*this).tok));
                p
            }) >= (min)
            {
                let mut c: libc::c_char =
                    *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                        LvalueRef::bind(&raw const (*this).tok.text),
                        0_usize,
                    ))
                    .as_ptr() as *const libc::c_char);
                (*this).tok = Lexer::next(LvalueRef::bind(&raw mut (*this).lex));
                Machine_Compiler::expression(
                    LvalueRef::bind(this),
                    if (c as i32) == (('^' as libc::c_char) as i32) {
                        p
                    } else {
                        (p) + (1)
                    },
                );
                ops_202_guard.init_unsafe(|| unsafe { let __static: Box<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ > = { let mut __v: Box<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ > = Box::new(ZeroInitialization::zero_init()); { temporary!(__tmp_118: [ (libc::c_char, Op) ; 5] = ZeroInitialization::zero_init());temporary!(__tmp_117: CxxInitializerList<(libc::c_char, Op)> = ZeroInitialization::zero_init());temporary!(__tmp_119: std_hash_char_ = ZeroInitialization::zero_init());temporary!(__tmp_120: std_equal_to_char_ = ZeroInitialization::zero_init());temporary!(__tmp_121: CxxAllocator<(libc::c_char, Op)> = ZeroInitialization::zero_init());std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___::constructor_13(&raw mut *__v, ParameterObject::bind(temporary!(__tmp_117 = CxxInitializerList::new(  temporary!(__tmp_118 = [ (   '+' as libc::c_char    ,  Op_add  ) , (   '-' as libc::c_char    ,  Op_sub  ) , (   '*' as libc::c_char    ,  Op_mul  ) , (   '/' as libc::c_char    ,  Op_div  ) , (   '^' as libc::c_char    ,  Op_pow  ) , ] )  as *const (libc::c_char, Op)   , 5) )) , 0_usize , LvalueRef::bind(temporary!(__tmp_119 = <std_hash_char_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_120 = <std_equal_to_char_ >::default() ) ), LvalueRef::bind(temporary!(__tmp_121 = CxxAllocator::zero_init() ) )) } ;
__v } ; libcc2rs::put_static_value(__static); std::cell::LazyCell::force(&*&raw const ops_202); });
                CxxVector::push_back((& mut ( * this ) . code ).bind_lvalue(),  Instr::on (   * ((std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___::at_6 ( LvalueRef::bind(&raw const (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ops_202)) ) , LvalueRef ::bind ( & c ) , ) ).as_ptr() as *const Op )   , 0_u32 , )  ) ;
            }
        }
    }
    pub unsafe fn unary(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Machine_Compiler;
        if Machine_Compiler::accept(LvalueRef::bind(this), '-' as libc::c_char) {
            Machine_Compiler::expression(LvalueRef::bind(this), 3);
            CxxVector::push_back((&mut (*this).code).bind_lvalue(), Instr::on(Op_neg, 0_u32));
            return;
        }
        if Machine_Compiler::accept(LvalueRef::bind(this), '(' as libc::c_char) {
            Machine_Compiler::expression(LvalueRef::bind(this), 1);
            Machine_Compiler::expect(LvalueRef::bind(this), ')' as libc::c_char);
            return;
        }
        let mut t: Token = (*this).tok;
        (*this).tok = Lexer::next(LvalueRef::bind(&raw mut (*this).lex));
        if (t.kind as i32) == (Token_Kind_number as i32) {
            CxxVector::push_back((&mut (*this).code).bind_lvalue(), Instr::with(t.value));
            return;
        }
        if (t.kind as i32) != (Token_Kind_name as i32) {
            {
                temporary!(__tmp_122: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut SyntaxError = Box::leak(Box::new(<SyntaxError>::zero_init()));
                        SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_122 =
                                    std::slice::from_raw_parts(
                                        c"expected a value".as_ptr(),
                                        (0..)
                                            .take_while(
                                                |&i| *(c"expected a value".as_ptr()).add(i) != 0
                                            )
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                            )),
                            t.pos,
                        );
                        __p
                    },
                    "SyntaxError",
                    [
                        ("11SyntaxError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        if Machine_Compiler::accept(LvalueRef::bind(this), '(' as libc::c_char) {
            let mut n: u16 = 0_u16;
            let mut __do_while = true;
            'loop_: while __do_while
                || (Machine_Compiler::accept(LvalueRef::bind(this), ',' as libc::c_char))
            {
                __do_while = false;
                Machine_Compiler::expression(LvalueRef::bind(this), 1);
                n.prefix_inc();
            }
            Machine_Compiler::expect(LvalueRef::bind(this), ')' as libc::c_char);
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (3 as usize) {
                    'for_body: {
                        if {
                            let _a: std_basic_string_view_char__std_char_traits_char__ =
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut functions_201))
                                    [i])
                                    .0;
                            operator_eq_27(_a, t.text)
                        } {
                            let mut in_: Instr = <Instr>::default();
                            in_.op = Op_call;
                            in_.anon_197.target = anon_198 {
                                fn_: (i as u16),
                                argc: n,
                            };
                            CxxVector::push_back((&mut (*this).code).bind_lvalue(), in_);
                            return;
                        }
                    }
                    i.prefix_inc();
                }
            }
            {
                temporary!(__tmp_125: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_123: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut SyntaxError = Box::leak(Box::new(<SyntaxError>::zero_init()));
                        SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_123 = {
                                    let mut __s = ::std::slice::from_raw_parts(
                                        c"no function ".as_ptr(),
                                        libc::strlen(c"no function ".as_ptr()),
                                    )
                                    .to_vec();
                                    __s.extend_from_slice(
                                        &(*temporary!(__tmp_124, {
                                            temporary!(__tmp_125 = CxxAllocator::zero_init());
                                            basic_string_construct_203(
                                                &raw mut __tmp_124,
                                                LvalueRef::bind(&t.text),
                                                LvalueRef::bind(&mut __tmp_125),
                                            )
                                        })),
                                    );
                                    __s
                                }
                            )),
                            t.pos,
                        );
                        __p
                    },
                    "SyntaxError",
                    [
                        ("11SyntaxError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        if Machine_Compiler::accept(LvalueRef::bind(this), '=' as libc::c_char) {
            Machine_Compiler::expression(LvalueRef::bind(this), 1);
            CxxVector::push_back(
                (&mut (*this).code).bind_lvalue(),
                Instr::on(
                    Op_store,
                    Machine::slot(LvalueRef::bind(&raw mut (*(*this).m)), t.text),
                ),
            );
            return;
        }
        CxxVector::push_back(
            (&mut (*this).code).bind_lvalue(),
            Instr::on(
                Op_load,
                Machine::slot(LvalueRef::bind(&raw mut (*(*this).m)), t.text),
            ),
        );
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Machine_Compiler>) {
        let _a0 = _a0.as_ptr() as *mut Machine_Compiler;
        (&raw mut (*this).m).write((*_a0).m);
        (&raw mut (*this).lex).write((*_a0).lex);
        (&raw mut (*this).tok).write((*_a0).tok);
        Constructor::construct(&raw mut (*this).code, ((&mut (*_a0).code).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).code));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Machine { globals_ : CxxVector<f64> , slots_ : std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___ , }
impl Machine {
    unsafe fn slot(
        this: LvalueRef<Self>,
        mut name: std_basic_string_view_char__std_char_traits_char__,
    ) -> u32 {
        let this = this.as_ptr() as *mut Machine;
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::find_66_class_std_basic_string_view_char__struct_std_less_void__struct_std___is_transparent ( LvalueRef::bind(&raw mut ( * this ) . slots_ . __base ) , LvalueRef ::bind ( & name ) , ) ;
        if {
            temporary!(__tmp_126: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_  = & it ;
                temporary!(__tmp_126 = std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . slots_ . __base ) , ) );
                operator_eq_190(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_126))
            }
        } {
            {
                temporary!(__tmp_128: u64 = ZeroInitialization::zero_init());
                temporary!(__tmp_127: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_, bool) = ZeroInitialization::zero_init());
                MoveAssignable::move_assign((& mut it ).bind_lvalue(), (& mut ( *temporary!(__tmp_127,   { temporary!(__tmp_128 =   ( (( * this ) . globals_ ).size() ) as u64   ); std___cpp2rust_tree_std_basic_string_char___std_pair_const_std_basic_string_char___unsigned_int___std___cpp2rust_key_of_map_std_basic_string_char___unsigned_int___std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int____true_::emplace_45_class_std_basic_string_view_char__ref_unsigned_long ( LvalueRef::bind(&raw mut ( * this ) . slots_ . __base ) , &raw mut __tmp_127 , LvalueRef ::bind ( & mut name ) , RvalueRef ::bind ( & mut __tmp_128 ) , ) }   )   ).0 ).bind_rvalue()).as_ptr()
            };
            CxxVector::push_back((&mut (*this).globals_).bind_lvalue(), (f32::NAN) as f64);
        }
        return (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ;
    }
    pub unsafe fn run(
        this: LvalueRef<Self>,
        mut src: std_basic_string_view_char__std_char_traits_char__,
    ) -> f64 {
        let this = this.as_ptr() as *mut Machine;
        object!(
            c,
            Machine_Compiler::constructor_1(LvalueRef::bind(&mut (*this)), src)
        );
        Machine_Compiler::expression(LvalueRef::bind(&raw mut c), 1);
        if (c.tok.kind as i32) != (Token_Kind_end as i32) {
            {
                temporary!(__tmp_129: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut SyntaxError = Box::leak(Box::new(<SyntaxError>::zero_init()));
                        SyntaxError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_129 = std::slice::from_raw_parts(
                                    c"trailing input".as_ptr(),
                                    (0..)
                                        .take_while(|&i| *(c"trailing input".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            c.tok.pos,
                        );
                        __p
                    },
                    "SyntaxError",
                    [
                        ("11SyntaxError", |__p| Box::new(__p)),
                        ("St13runtime_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        CxxVector::push_back((&mut c.code).bind_lvalue(), Instr::on(Op_halt, 0_u32));
        object!(
            st,
            std_stack_double__std_vector_double__std_allocator_double___::constructor_1()
        );
        let mut pop: FnPtr<fn() -> f64> = lambda!(
            {
                let st: *mut std_stack_double__std_vector_double__std_allocator_double___ = &mut st;
            },
            || -> f64 {
                let mut v: f64 =
                    *((std_stack_double__std_vector_double__std_allocator_double___::top_11(
                        LvalueRef::bind(&raw mut (*st)),
                    ))
                    .as_ptr() as *mut f64);
                std_stack_double__std_vector_double__std_allocator_double___::pop(LvalueRef::bind(
                    &raw mut (*st),
                ));
                return v;
            }
        );
        {
            let mut ip: *const Instr = ((c.code).data()).cast_const();
            'loop_: while true {
                'for_body: {
                    'switch: {
                        match { (*ip).op } {
                            __v if __v == Op_push => {
                                std_stack_double__std_vector_double__std_allocator_double___::push_13 ( LvalueRef::bind(&raw mut st ) , LvalueRef ::bind ( & ( * ip ) . anon_197 . number ) , ) ;
                                break 'switch;
                            }
                            __v if __v == Op_add => {
                                let mut b: f64 = pop.call();
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) += b ;
                                break 'switch;
                            }
                            __v if __v == Op_sub => {
                                let mut b: f64 = pop.call();
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) -= b ;
                                break 'switch;
                            }
                            __v if __v == Op_mul => {
                                let mut b: f64 = pop.call();
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) *= b ;
                                break 'switch;
                            }
                            __v if __v == Op_div => {
                                let mut b: f64 = pop.call();
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) /= b ;
                                break 'switch;
                            }
                            __v if __v == Op_pow => {
                                let mut b: f64 = pop.call();
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) = (  * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 )   ).powf( b  ) ;
                                break 'switch;
                            }
                            __v if __v == Op_neg => {
                                ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) = - ( * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 ) ) ;
                                break 'switch;
                            }
                            __v if __v == Op_load => {
                                std_stack_double__std_vector_double__std_allocator_double___::push_13 ( LvalueRef::bind(&raw mut st ) , LvalueRef ::bind ( & (*(( * this ) . globals_ ).element(   ( * ip ) . anon_197 . slot as usize    )) ) , ) ;
                                break 'switch;
                            }
                            __v if __v == Op_store => {
                                (*(( * this ) . globals_ ).element(   ( * ip ) . anon_197 . slot as usize    )) =   * ((std_stack_double__std_vector_double__std_allocator_double___::top_11 ( LvalueRef::bind(&raw mut st ) , ) ).as_ptr() as *mut f64 )   ;
                                break 'switch;
                            }
                            __v if __v == Op_call => {
                                let mut args: [f64; 8] = std::array::from_fn::<_, 8, _>(|_| 0_f64);
                                {
                                    let mut i: i32 = (*ip).anon_197.target.argc as i32;
                                    'loop_: while (i.postfix_dec()) > (0) {
                                        args[i as usize] = pop.call();
                                    }
                                }
                                {
                                    temporary!(__tmp_130: f64 = ZeroInitialization::zero_init());
                                    {
                                        let __object = &raw mut st;
                                        temporary!(
                                            __tmp_130 = {
                                                let _arg1: i32 = (*ip).anon_197.target.argc as i32;
                                                (((*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut functions_201,
                                                ))
                                                    [(*ip).anon_197.target.fn_ as usize])
                                                    .1)
                                                    .unwrap()(
                                                    ((args).as_mut_ptr()).cast_const(),
                                                    _arg1,
                                                )
                                            }
                                        );
                                        std_stack_double__std_vector_double__std_allocator_double___::push_14 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_130 ) , )
                                    }
                                };
                                break 'switch;
                            }
                            __v if __v == Op_halt => {
                                return pop.call();
                            }
                            _ => {}
                        }
                    };
                }
                ip.prefix_inc();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Machine>>) {
        let _a0 = _a0.as_ptr() as *const Machine;
        Constructor::construct(
            &raw mut (*this).globals_,
            ((&(*_a0).globals_).bind_lvalue_const(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).globals_));
            }
        });
        std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_3(&raw mut (*this).slots_, LvalueRef::bind(& ( * _a0 ) . slots_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).slots_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Machine>) {
        let _a0 = _a0.as_ptr() as *mut Machine;
        Constructor::construct(
            &raw mut (*this).globals_,
            ((&mut (*_a0).globals_).bind_rvalue(),),
        );
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).globals_));
            }
        });
        std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_4(&raw mut (*this).slots_, RvalueRef::bind(& mut ( * _a0 ) . slots_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).slots_));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).globals_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).globals_));
            }
        });
        std_map_std_basic_string_char___unsigned_int__std_less_void___std_allocator_std_pair_const_std_basic_string_char___unsigned_int___::constructor_1(&raw mut (*this).slots_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).slots_));
            }
        });
    }
}
static mut ops_202 : std::cell::LazyCell < Box<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ > > = std::cell::LazyCell ::new(|| unsafe { { let __static: Box<std_unordered_map_char__Op__std_hash_char___std_equal_to_char___std_allocator_std_pair_const_char__Op___ > = libcc2rs::take_static_value() ; libcc2rs::register_static_destructor(|| Destructible::destroy(ReferenceBinding::bind_lvalue(&mut **std::cell::LazyCell::force_mut(&mut *&raw mut ops_202)))); __static } } ) ;
static ops_202_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(m, Machine::constructor_1());
    object!(
        report,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    {
        temporary!(__tmp_132: [ std_basic_string_view_char__std_char_traits_char__ ; 11] = ZeroInitialization::zero_init());
        temporary!(__tmp_131: CxxInitializerList<std_basic_string_view_char__std_char_traits_char__> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<std_basic_string_view_char__std_char_traits_char__> = temporary!(
            __tmp_131 = CxxInitializerList::new(
                temporary!(
                    __tmp_132 = [
                        operator_literal_sv_30(c"1 + 2 * 3".as_ptr(), 9_usize,),
                        operator_literal_sv_30(c"x = 2 ^ 3 ^ 2".as_ptr(), 13_usize,),
                        operator_literal_sv_30(c"-x / 4 + sqrt(16)".as_ptr(), 17_usize,),
                        operator_literal_sv_30(c"max(1, x, 7) - hypot(3, 4)".as_ptr(), 26_usize,),
                        operator_literal_sv_30(c"y".as_ptr(), 1_usize,),
                        operator_literal_sv_30(c"1 +".as_ptr(), 3_usize,),
                        operator_literal_sv_30(c"2 $ 3".as_ptr(), 5_usize,),
                        operator_literal_sv_30(c"foo(1)".as_ptr(), 6_usize,),
                        operator_literal_sv_30(c"(1".as_ptr(), 2_usize,),
                        operator_literal_sv_30(c"1 2".as_ptr(), 3_usize,),
                        operator_literal_sv_30(c"1e400".as_ptr(), 5_usize,),
                    ]
                ) as *const std_basic_string_view_char__std_char_traits_char__,
                11
            )
        );
        let mut __begin1: *const std_basic_string_view_char__std_char_traits_char__ =
            (*__range1).begin();
        let mut __end1: *const std_basic_string_view_char__std_char_traits_char__ =
            (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut src: std_basic_string_view_char__std_char_traits_char__ = *__begin1;
            {
                temporary!(__tmp_133: std___cpp2rust_set_width = ZeroInitialization::zero_init());
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _stream: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut report . __base ) , Some(left_115 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_133 = setw_177 ( 28 , ) ); operator_shl_176 ( LvalueRef ::bind ( _stream ) , LvalueRef ::bind ( & mut __tmp_133 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_28 ( LvalueRef ::bind ( _out ) , src , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                    operator_shl_160(LvalueRef::bind(_out), c" = ".as_ptr())
                }
            };
            match ::libcc2rs::catch::<()>(&["11SyntaxError"], || unsafe {
                {
                    let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
                        temporary!(__tmp_134: std___cpp2rust_set_width = ZeroInitialization::zero_init());
                        & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut ( * ((  { let _stream: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut report . __base ) , Some(right_116 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_134 = setw_177 ( 10 , ) ); operator_shl_176 ( LvalueRef ::bind ( _stream ) , LvalueRef ::bind ( & mut __tmp_134 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , Some(fixed_119 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
                    };
                    {
                        temporary!(__tmp_135: std___cpp2rust_set_precision = ZeroInitialization::zero_init());
                        std_basic_ostream_char__std_char_traits_char__ :: operator_shl_16 ( LvalueRef::bind(&raw mut ( * ((  { let _stream: *mut std_basic_ostream_char__std_char_traits_char__  = __chain0 ; temporary!(__tmp_135 = setprecision_179 ( 3 , ) ); operator_shl_178 ( LvalueRef ::bind ( _stream ) , LvalueRef ::bind ( & mut __tmp_135 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , Machine::run ( LvalueRef::bind(&raw mut m ) , src , ) , )
                    };
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Err(__caught) => {
                    if let Some(__thrown) = __caught.get::<*mut SyntaxError>("11SyntaxError") {
                        let e: *const SyntaxError = __thrown;
                        {
                            let __chain0 : *mut std_basic_ostream_char__std_char_traits_char__ = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut report . __base ; operator_shl_160 ( LvalueRef ::bind ( _out ) , c"error: " .as_ptr() , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_160 ( LvalueRef ::bind ( _out ) , std_runtime_error::what_virtual ( LvalueRef::bind(&raw const ( * e ) . __base ) , ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_160 ( LvalueRef ::bind ( _out ) , c" (" .as_ptr() , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                            let __chain1 : *mut std_basic_ostream_char__std_char_traits_char__ = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut ( * __chain0 ) ) , Some(hex_118 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , Some(showbase_114 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) ,   ( * e ) . where_ as u64   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                            {
                                let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut ( * __chain1 ) ) , Some(dec_117 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ;
                                operator_shl_160(LvalueRef::bind(_out), c")".as_ptr())
                            };
                        }
                    } else {
                        unreachable!()
                    }
                }
                _ => unreachable!(),
            };
            {
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut report.__base;
                operator_shl_159(LvalueRef::bind(_out), '\n' as libc::c_char)
            };
        }
    }
    {
        temporary!(__tmp_136: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_182));
            temporary!(
                __tmp_136,
                std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12(
                    LvalueRef::bind(&raw const report),
                    &raw mut __tmp_136,
                )
            );
            operator_shl_29(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_136))
        }
    };
    object!(
        in_,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |in_| {
            temporary!(__tmp_137: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(in_, LvalueRef::bind(temporary!(__tmp_137, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_12 ( LvalueRef::bind(&raw const report ) , &raw mut __tmp_137 , ) ) ),  8 as std__Ios_Openmode   )
        }
    );
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    let mut errors: std_bitset_16_ = <std_bitset_16_>::default();
    {
        let mut i: i32 = 0;
        'loop_: while std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
            &raw const (*(*((getline_163(
                LvalueRef::bind(&mut in_.__base),
                LvalueRef::bind(&mut line),
            ))
            .as_ptr()
                as *mut std_basic_istream_char__std_char_traits_char__))
                .__vbase_ptr),
        )) {
            'for_body: {
                {
                    temporary!(__tmp_138: std_bitset_16__reference = ZeroInitialization::zero_init());
                    std_bitset_16__reference::operator_assign_1(
                        LvalueRef::bind(
                            &mut (*(temporary!(
                                __tmp_138 = std_bitset_16_::operator_index_20(
                                    LvalueRef::bind(&raw mut errors),
                                    i as usize,
                                )
                            ))),
                        ),
                        ((line).find_chars(
                            ::std::slice::from_raw_parts(
                                c"error".as_ptr(),
                                libc::strlen(c"error".as_ptr()),
                            ),
                            0_usize,
                        )) != (usize::MAX),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    std_basic_ostream_char__std_char_traits_char__::operator_shl_3(
        LvalueRef::bind(
            &raw mut (*(({
                let __object = &raw mut (*(({
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _os: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_182));
                        operator_shl_165(LvalueRef::bind(_os), LvalueRef::bind(&errors))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_159(LvalueRef::bind(_out), ' ' as libc::c_char)
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                let _value: u64 = std_bitset_16_::count(LvalueRef::bind(&raw const errors)) as u64;
                std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__)),
        ),
        Some(
            endl_162
                as unsafe fn(
                    LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
                )
                    -> LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
        ),
    );
    0
}
pub unsafe fn allocator_max_size_204(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_205(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_206(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_207(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_208(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_209(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_max_size_210(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_211(_a0: LvalueRef<Const<CxxAllocator<Instr>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Instr>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Instr>() as u64) as usize;
}
pub unsafe fn allocator_construct_212(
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
pub unsafe fn allocator_construct_213(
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
pub unsafe fn allocator_construct_214(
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
pub unsafe fn allocator_construct_215(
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
pub unsafe fn allocator_construct_216(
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
pub unsafe fn allocator_construct_217(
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
pub unsafe fn allocator_construct_218(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_219(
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
pub unsafe fn allocator_construct_220(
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
pub unsafe fn allocator_construct_221(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_222(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_223(
    _a0: LvalueRef<CxxAllocator<Instr>>,
    mut object: *mut Instr,
    args: RvalueRef<Instr>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Instr>;
    let args = args.as_ptr() as *mut Instr;
    {
        let __p: *mut Instr = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_224(
    _a0: LvalueRef<CxxAllocator<Instr>>,
    mut object: *mut Instr,
    args: LvalueRef<Const<Instr>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Instr>;
    let args = args.as_ptr() as *const Instr;
    {
        let __p: *mut Instr = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_225(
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
pub unsafe fn allocator_construct_226(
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
pub unsafe fn allocator_destroy_227(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut object: *mut std___cpp2rust_locale_facet,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
}
pub unsafe fn allocator_destroy_228(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_229(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_230(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_231(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_232(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_destroy_233(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_234(_a0: LvalueRef<CxxAllocator<Instr>>, mut object: *mut Instr) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Instr>;
}
pub unsafe fn throwing_allocator_allocate_235(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_locale_facet>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_locale_facet {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_locale_facet>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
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
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<std___cpp2rust_locale_facet> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn throwing_allocator_allocate_237(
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
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_238(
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
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_239(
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
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_240(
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
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_241(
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
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_242(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<f64>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<f64>() as u64) as usize)
    {
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_243(
    self_: LvalueRef<CxxAllocator<Instr>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Instr {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Instr>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Instr>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Instr>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_236();
    }
    return <CxxAllocator<Instr> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_244(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_24(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_236() {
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
pub unsafe fn throwing___throw_bad_array_new_length_245() {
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
pub unsafe fn checked_array_size_171(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_245();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<libc::c_char>() as u64)) >> (47)) != (0_u64)
    {
        throwing___throw_bad_alloc_236();
    }
    return n;
}
pub unsafe fn checked_array_size_196(mut n: usize) -> usize {
    if (n)
        > (((-1_i32 as usize) as u64)
            .wrapping_div(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64)
            as usize)
    {
        throwing___throw_bad_array_new_length_245();
    }
    if (((n as u64).wrapping_mul(::std::mem::size_of::<*mut std___cpp2rust_hash_link>() as u64))
        >> (47))
        != (0_u64)
    {
        throwing___throw_bad_alloc_236();
    }
    return n;
}
pub unsafe fn allocator_operator_EqualEqual_246(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_247(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_248(
    _a0: LvalueRef<Const<CxxAllocator<f64>>>,
    _a1: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<f64>;
    return true;
}
pub unsafe fn pair_construct_183(
    __return: *mut (Vec<libc::c_char>, u32),
    first: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    second: RvalueRef<u64>,
) {
    let first = first.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let second = second.as_ptr() as *mut u64;
    {
        temporary!(__tmp_139: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                temporary!(__tmp_139 = CxxAllocator::zero_init());
                basic_string_construct_203(
                    &raw mut (*__return).0,
                    LvalueRef::bind(first),
                    LvalueRef::bind(&mut __tmp_139),
                )
            };
            (&raw mut (*__return).1).write((*second) as u32);
        }
    };
    return;
}
pub unsafe fn basic_string_construct_155(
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
                let mut __tmp_140 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_140);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_rbegin_153(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_141: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_141 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_154(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_142: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_142 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_insert_157(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_144: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_144 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_143,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_143).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_145: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_145 = vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_249(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_145),
            )
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn basic_string_operator_EqualEqual_45(
    mut a: *const libc::c_char,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) -> bool {
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    return (0)
        == ((*b).compare_chars(&::std::slice::from_raw_parts(a, libc::strlen(a)).to_vec()) as i32);
}
pub unsafe fn literal_s_200(
    __return: *mut Vec<libc::c_char>,
    mut chars: *const libc::c_char,
    mut n: usize,
) {
    __return.write(
        std::slice::from_raw_parts(chars, n)
            .to_vec()
            .iter()
            .copied()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_convert_3(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    return {
        let mut __v: std_basic_string_view_char__std_char_traits_char__ =
            ZeroInitialization::zero_init();
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            &raw mut __v,
            (*self_).as_ptr(),
            (*self_).len() - 1,
        );
        __v
    };
}
pub unsafe fn basic_string_construct_203(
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
pub unsafe fn basic_string_get_allocator_173(
    __return: *mut CxxAllocator<libc::c_char>,
    _a0: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    __return.write(CxxAllocator::zero_init());
    return;
}
pub unsafe fn char_traits_eq_26(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_25(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    {
        return (((*a) as u8) as i32) < (((*b) as u8) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_length_161(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_123(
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
pub unsafe fn char_traits_copy_126(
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
pub unsafe fn char_traits_eof_120() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_eof_127() -> u32 {
    return -1_i32 as u32;
}
pub unsafe fn char_traits_to_int_type_122(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_int_type_125(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.as_ptr() as *const i32;
    {
        {
            return (*c) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_124(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_to_char_type_129(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.as_ptr() as *const u32;
    return (*c) as i32;
}
pub unsafe fn char_traits_eq_int_type_121(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_int_type_128(
    a: LvalueRef<Const<u32>>,
    b: LvalueRef<Const<u32>>,
) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_174(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
}
pub unsafe fn check_position_250(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_148: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_146: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_24(
                (*temporary!(
                    __tmp_146 = {
                        let mut __tmp2 = {
                            let mut __s = {
                                let mut __tmp2 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __tmp2 = std::slice::from_raw_parts(
                                                c"basic_string::".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| {
                                                        *(c"basic_string::".as_ptr()).add(i) != 0
                                                    })
                                                    .count()
                                                    + 1,
                                            )
                                            .to_vec();
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                name,
                                                (0..).position(|i| *(name).add(i) == 0).unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": __pos (which is ".as_ptr(),
                                            (0..)
                                                .position(|i| {
                                                    *(c": __pos (which is ".as_ptr()).add(i) == 0
                                                })
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars(
                                        (*temporary!(
                                            __tmp_147 = u64::format_into(
                                                pos as u64,
                                                &mut std::fmt::NumBuffer::new()
                                            )
                                            .bytes()
                                            .map(|__b| __b as libc::c_char)
                                            .chain([0])
                                            .collect::<Vec<_>>()
                                        ))
                                        .chars(),
                                    );
                                    __s
                                };
                                __tmp2.pop();
                                __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                    c") > this->size() (which is ".as_ptr(),
                                    (0..)
                                        .position(|i| {
                                            *(c") > this->size() (which is ".as_ptr()).add(i) == 0
                                        })
                                        .unwrap(),
                                ));
                                __tmp2.push(0);
                                __tmp2
                            };
                            __s.append_chars(
                                (*temporary!(
                                    __tmp_148 = u64::format_into(
                                        ((*self_).len() - 1) as u64,
                                        &mut std::fmt::NumBuffer::new()
                                    )
                                    .bytes()
                                    .map(|__b| __b as libc::c_char)
                                    .chain([0])
                                    .collect::<Vec<_>>()
                                ))
                                .chars(),
                            );
                            __s
                        };
                        __tmp2.pop();
                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                            c")".as_ptr(),
                            (0..).position(|i| *(c")".as_ptr()).add(i) == 0).unwrap(),
                        ));
                        __tmp2.push(0);
                        __tmp2
                    }
                ))
                .as_ptr(),
            )
        };
    }
}
pub unsafe fn throwing_basic_string_substr_50(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    check_position_250(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add(n), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_basic_string_insert_249(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    check_position_250(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars(pos, (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn check_memory_of_vector_251(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_236();
    }
}
pub unsafe fn check_memory_of_vector_252(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_236();
    }
}
pub unsafe fn throwing_vector_construct_158(
    __return: *mut CxxVector<libc::c_char>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_244(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_252(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_46(
    self_: LvalueRef<CxxVector<std___cpp2rust_locale_facet>>,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<std___cpp2rust_locale_facet>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_244(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_251(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_resize_175(self_: LvalueRef<CxxVector<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<libc::c_char>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_244(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_252(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = libc::c_char;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> libc::c_char {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    unsafe fn postfix_increment(
        __return: *mut std_istreambuf_iterator_char____proxy,
        a: LvalueRef<Self>,
    ) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type IndirectionResult = i32;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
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
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    type PostfixIncrementResult = std_istreambuf_iterator_wchar_t____proxy;
    unsafe fn postfix_increment(
        __return: *mut std_istreambuf_iterator_wchar_t____proxy,
        a: LvalueRef<Self>,
    ) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type IndirectionResult = LvalueRef<(Vec<libc::c_char>, u32)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Vec<libc::c_char>, u32)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (Vec<libc::c_char>, u32))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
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
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_
{
    type IndirectionResult = LvalueRef<(libc::c_char, Op)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(libc::c_char, Op)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (libc::c_char, Op))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_char_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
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
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Instr {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Instr {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char___unsigned_int___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_char__Op___false_
{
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
impl MoveAssignable for std_basic_istringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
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
impl MoveAssignable for std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_bitset_16__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_16__reference::copy_assign is never defined")
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_23);
    std::cell::LazyCell::force(&*&raw const none_34);
    std::cell::LazyCell::force(&*&raw const ctype_35);
    std::cell::LazyCell::force(&*&raw const numeric_36);
    std::cell::LazyCell::force(&*&raw const collate_37);
    std::cell::LazyCell::force(&*&raw const time_38);
    std::cell::LazyCell::force(&*&raw const monetary_39);
    std::cell::LazyCell::force(&*&raw const messages_40);
    std::cell::LazyCell::force(&*&raw const all_41);
    std::cell::LazyCell::force(&*&raw const boolalpha_80);
    std::cell::LazyCell::force(&*&raw const dec_81);
    std::cell::LazyCell::force(&*&raw const fixed_82);
    std::cell::LazyCell::force(&*&raw const hex_83);
    std::cell::LazyCell::force(&*&raw const internal_84);
    std::cell::LazyCell::force(&*&raw const left_85);
    std::cell::LazyCell::force(&*&raw const oct_86);
    std::cell::LazyCell::force(&*&raw const right_87);
    std::cell::LazyCell::force(&*&raw const scientific_88);
    std::cell::LazyCell::force(&*&raw const showbase_89);
    std::cell::LazyCell::force(&*&raw const showpoint_90);
    std::cell::LazyCell::force(&*&raw const showpos_91);
    std::cell::LazyCell::force(&*&raw const skipws_92);
    std::cell::LazyCell::force(&*&raw const unitbuf_93);
    std::cell::LazyCell::force(&*&raw const uppercase_94);
    std::cell::LazyCell::force(&*&raw const adjustfield_95);
    std::cell::LazyCell::force(&*&raw const basefield_96);
    std::cell::LazyCell::force(&*&raw const floatfield_97);
    std::cell::LazyCell::force(&*&raw const badbit_98);
    std::cell::LazyCell::force(&*&raw const eofbit_99);
    std::cell::LazyCell::force(&*&raw const failbit_100);
    std::cell::LazyCell::force(&*&raw const goodbit_101);
    std::cell::LazyCell::force(&*&raw const app_102);
    std::cell::LazyCell::force(&*&raw const ate_103);
    std::cell::LazyCell::force(&*&raw const binary_104);
    std::cell::LazyCell::force(&*&raw const in_105);
    std::cell::LazyCell::force(&*&raw const out_106);
    std::cell::LazyCell::force(&*&raw const trunc_107);
    std::cell::LazyCell::force(&*&raw const __noreplace_108);
    std::cell::LazyCell::force(&*&raw const beg_109);
    std::cell::LazyCell::force(&*&raw const cur_110);
    std::cell::LazyCell::force(&*&raw const end_111);
    std::cell::LazyCell::force(&*&raw const upper_134);
    std::cell::LazyCell::force(&*&raw const lower_135);
    std::cell::LazyCell::force(&*&raw const alpha_136);
    std::cell::LazyCell::force(&*&raw const digit_137);
    std::cell::LazyCell::force(&*&raw const xdigit_138);
    std::cell::LazyCell::force(&*&raw const space_139);
    std::cell::LazyCell::force(&*&raw const print_140);
    std::cell::LazyCell::force(&*&raw const graph_141);
    std::cell::LazyCell::force(&*&raw const cntrl_142);
    std::cell::LazyCell::force(&*&raw const punct_143);
    std::cell::LazyCell::force(&*&raw const alnum_144);
    std::cell::LazyCell::force(&*&raw const blank_145);
    std::cell::LazyCell::force(&*&raw const table_size_146);
    std::cell::LazyCell::force(&*&raw const id_54);
    std::cell::LazyCell::force(&*&raw const id_58);
    std::cell::LazyCell::force(&*&raw const id_56);
    std::cell::LazyCell::force(&*&raw const kWords_164);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_180);
    std::cell::LazyCell::force(&*&raw const cout_182);
    std::cell::LazyCell::force(&*&raw const functions_201);
}
