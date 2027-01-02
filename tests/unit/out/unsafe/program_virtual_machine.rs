#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<libc::c_char > { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; object!(position,  RandomAccessIterator<libc::c_char>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ { type DifferenceType = i64 ; type ValueType = libc::c_char ; type Pointer = *mut libc::c_char ; type Reference = LvalueRef<libc::c_char >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *mut (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<(Vec<libc::c_char>, Op) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true__ { type DifferenceType = i64 ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *const (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, Op) >>; type IteratorCategory = BidirectionalIteratorTag ; }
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false__ { type DifferenceType = i64 ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { base_ : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true__ { type DifferenceType = i64 ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> i64 {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return ({
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_2, __tmp_4,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_2 ).bind_lvalue_const(), (__tmp_4 ).bind_lvalue_const()); __r} } }
    }) as i64;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_plus_void_ {
    __empty: EmptyObject,
}
impl std_plus_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.as_ptr() as *const std_plus_void_;
        let a = a.as_ptr() as *mut i64;
        let b = b.as_ptr() as *mut i64;
        return (*a) + (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_minus_void_ {
    __empty: EmptyObject,
}
impl std_minus_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.as_ptr() as *const std_minus_void_;
        let a = a.as_ptr() as *mut i64;
        let b = b.as_ptr() as *mut i64;
        return (*a) - (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_multiplies_void_ {
    __empty: EmptyObject,
}
impl std_multiplies_void_ {
    pub unsafe fn operator_call_1_long_ref_long_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i64>,
        b: LvalueRef<i64>,
    ) -> i64 {
        let this = this.as_ptr() as *const std_multiplies_void_;
        let a = a.as_ptr() as *mut i64;
        let b = b.as_ptr() as *mut i64;
        return (*a) * (*b);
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_type_index_ {
    __empty: EmptyObject,
}
impl std_less_std_type_index_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_type_index>>,
        b: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_type_index_;
        let a = a.as_ptr() as *const std_type_index;
        let b = b.as_ptr() as *const std_type_index;
        return std_type_index::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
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
}pub unsafe fn __cpp2rust_new_node_3 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_4 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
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
}pub unsafe fn __cpp2rust_new_node_5 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *mut std_type_index;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_2_1(__p,   * args_1   , RvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    let args = args.as_ptr() as *const (Vec<libc::c_char>, Op);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_7 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)> >>, args: RvalueRef<(Vec<libc::c_char>, Op) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, Op);
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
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
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)> >>, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__{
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
}pub unsafe fn __cpp2rust_new_node_10 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let args =  args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_11 ( allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>, args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____{
    let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let args =  args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = Box::leak(Box::new(<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >::zero_init()));
            std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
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
pub unsafe fn __cpp2rust_delete_13(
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
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    mut object : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____,
) {
    let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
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
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, Op)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_16(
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
pub unsafe fn __cpp2rust_copied_17(
    __return: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>,
    allocator: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) {
    let allocator =  allocator.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_18(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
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
pub unsafe fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) -> bool {
    let a =  a.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let b =  b.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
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
pub unsafe fn __cpp2rust_takes_memory_23(
    a: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
    b: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) -> bool {
    let a =  a.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let b =  b.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_25(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_26(
    allocator: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
    other: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
) {
    let allocator =  allocator.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let other =  other.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_27(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, Op)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, Op)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, Op)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, Op)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_28(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_29(
    allocator: LvalueRef<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >,
    other: LvalueRef<Const<CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> >>,
) {
    let allocator =  allocator.as_ptr() as *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    let other =  other.as_ptr() as *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  ;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
pub struct std_invalid_argument {
    pub __base: std_logic_error,
}
impl std_invalid_argument {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_invalid_argument>(c"St16invalid_argument"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_invalid_argument>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_logic_error>() {
                return (base_ptr!(__p, __base) as *mut std_logic_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_invalid_argument, __base.__base)
                as *mut std_invalid_argument;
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
impl std_invalid_argument {
    unsafe fn delete_virtual(__p: *mut std_invalid_argument) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_invalid_argument {
    unsafe fn destroy_virtual(this: LvalueRef<std_invalid_argument>) {
        let __p = this.as_ptr() as *mut std_invalid_argument;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_invalid_argument {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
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
        let _a0 = _a0.as_ptr() as *const std_invalid_argument;
        std_logic_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
            }
        });
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_invalid_argument::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_invalid_argument>) {
        let _a0 = _a0.as_ptr() as *mut std_invalid_argument;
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
            temporary!(__tmp_6: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_locale::constructor_3(&raw mut __tmp_6, name)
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
            && ({
                let mut __tmp_7 = { (libc::setlocale(category, std::ptr::null())).cast_const() };
                (*name) == {
                    std::slice::from_raw_parts(
                        __tmp_7,
                        (0..).take_while(|&i| *(__tmp_7).add(i) != 0).count() + 1,
                    )
                    .to_vec()
                }
            })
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
            throwing_vector_resize_45(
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
                throwing_vector_resize_45(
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
                            &mut *((*this).names).element(i as usize) as *mut Vec<libc::c_char>,
                            &*((*other).names).element(i as usize) as *const Vec<libc::c_char>,
                        ) {
                            (__tmp_8, __tmp_9) => {
                                (*__tmp_8) = (*__tmp_9).clone();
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
                        let mut __tmp_10 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_46))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_10, libc::strlen(__tmp_10)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_47))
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
                temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_11 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_11),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_12 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_12),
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
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                                temporary!(
                                    __tmp_15,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_15).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_15,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_48,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_15).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_13, __tmp_14) => {
                                    (*__tmp_13) = std::mem::replace(&mut (*__tmp_14), vec![0]);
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
                            temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_16 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_17 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_48,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_17,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_17).add(i) != 0)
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
                                    &mut *((*impl_).names).element(i as usize)
                                        as *mut Vec<libc::c_char>,
                                    temporary!(__tmp_20, {
                                        let _pos: usize = begin;
                                        let _n: usize = if (end) == (usize::MAX) {
                                            usize::MAX
                                        } else {
                                            (end).wrapping_sub(begin)
                                        };
                                        throwing_basic_string_substr_49(
                                            &raw mut __tmp_20,
                                            LvalueRef::bind(&text),
                                            _pos,
                                            _n,
                                        )
                                    })
                                        as *mut Vec<libc::c_char>,
                                ) {
                                    (__tmp_18, __tmp_19) => {
                                        (*__tmp_18) = std::mem::replace(&mut (*__tmp_19), vec![0]);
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
                (__tmp_21, __tmp_22) => {
                    (*__tmp_21) = (*__tmp_22).clone();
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
                    temporary!(__tmp_23: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_23,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_23,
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
        classic_50_guard.init_unsafe(|| unsafe {
            let __static: Box<std_locale> = {
                let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
                std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const classic_50);
        });
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_50)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_43() -> LvalueRef<std_locale> {
    global_51_guard.init_unsafe(|| unsafe {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_2(
                &raw mut *__v,
                LvalueRef::bind((std_locale::classic()).as_ptr() as *const std_locale),
            );
            __v
        };
        libcc2rs::put_static_value(__static);
        std::cell::LazyCell::force(&*&raw const global_51);
    });
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_51)),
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
            temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
            !((*temporary!(
                __tmp_24,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_24,)
            )) == {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        } {
            {
                temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_25,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_25,)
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
pub unsafe fn __cpp2rust_find_facet_52(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_53))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_53))),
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
pub unsafe fn __cpp2rust_find_facet_54(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_55))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_55))),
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
pub unsafe fn __cpp2rust_find_facet_56(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_57))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_57))),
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
pub unsafe fn use_facet_58(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_52(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_59(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_54(LvalueRef::bind(loc));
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
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_56(LvalueRef::bind(loc));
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
static mut kinds_46: std::cell::LazyCell<[*const libc::c_char; 12]> =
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
static mut order_47: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_48: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut classic_50: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_50),
            ))
        });
        __static
    }
});
static classic_50_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
static mut global_51: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = libcc2rs::take_static_value();
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_51),
            ))
        });
        __static
    }
});
static global_51_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
            LvalueRef::bind((generic_category_61()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_61()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_26: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_26 = make_error_code_62(e,)))
        });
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
            LvalueRef::bind((system_category_63()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_63()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_64(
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
            temporary!(__tmp_27: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_27 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_64(LvalueRef::bind(&mut __tmp_27), LvalueRef::bind(condition))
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
            let mut __tmp_28 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_28,
                (0..).take_while(|&i| *(__tmp_28).add(i) != 0).count() + 1,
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
            let mut __tmp_29 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_29,
                (0..).take_while(|&i| *(__tmp_29).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_61()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_61() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_65);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_65)).__base);
}
pub unsafe fn system_category_63() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_66);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_66)).__base);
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
            temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_30,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_30,)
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
            temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_31 = {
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
                                __tmp_32,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_32,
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
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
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
            temporary!(__tmp_34: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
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
static mut category_65: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_65),
                ))
            });
            __static
        }
    });
static mut category_66: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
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
pub unsafe fn operator_bitand_67(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_68(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_69(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_70(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_68(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_36, __tmp_35) => {
                __tmp_35.write(__tmp_36);
                __tmp_35
            }
        },
    );
}
pub unsafe fn operator_bitand_assign_71(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_67(_a, b)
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
pub type std__Ios_Openmode = i32;
pub const std__Ios_Openmode__S_app: std__Ios_Openmode = 1;
pub const std__Ios_Openmode__S_ate: std__Ios_Openmode = 2;
pub const std__Ios_Openmode__S_bin: std__Ios_Openmode = 4;
pub const std__Ios_Openmode__S_in: std__Ios_Openmode = 8;
pub const std__Ios_Openmode__S_out: std__Ios_Openmode = 16;
pub const std__Ios_Openmode__S_trunc: std__Ios_Openmode = 32;
pub const std__Ios_Openmode__S_noreplace: std__Ios_Openmode = 64;
pub unsafe fn operator_bitand_72(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_73(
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
pub unsafe fn operator_bitand_74(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_75(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_76(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_75(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_40, __tmp_39) => {
                __tmp_39.write(__tmp_40);
                __tmp_39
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
#[derive(TypeTraits)]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible)]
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
            let mut __tmp_41 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_41,
                (0..).take_while(|&i| *(__tmp_41).add(i) != 0).count() + 1,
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
pub unsafe fn iostream_category_77() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_78);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_78)).__base);
}
pub unsafe fn make_error_code_62(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_77()).as_ptr() as *const std_error_category),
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
pub static mut boolalpha_79: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_80: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_81: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_82: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_83: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_84: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_85: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_86: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_87: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_88: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_89: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_90: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_91: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_92: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_93: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_94: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_68(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_68(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_95: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_68(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_68(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_96: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_68(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_97: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_98: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_99: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_100: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_101: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_102: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_103: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_104: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_105: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_106: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut __noreplace_107: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_108: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_109: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_110: std::cell::LazyCell<std__Ios_Seekdir> =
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
            operator_bitor_assign_70(LvalueRef::bind(_a), flags)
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
                operator_bitand_67(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_69(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_67(_a, mask)
            };
            operator_bitor_68(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_71(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_69(_a)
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
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_111);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_111)) = sync;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_112)).postfix_inc();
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
            operator_bitor_68(_a, 2 as std__Ios_Fmtflags)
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
                operator_bitor_assign_76(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_74(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_42: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_42,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_42,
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
pub unsafe fn dec_113(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        2 as std__Ios_Fmtflags,
        74 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
pub unsafe fn hex_114(stream: LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base> {
    let stream = stream.as_ptr() as *mut std_ios_base;
    std_ios_base::setf_7(
        LvalueRef::bind(&raw mut (*stream)),
        8 as std__Ios_Fmtflags,
        74 as std__Ios_Fmtflags,
    );
    return LvalueRef::bind(stream);
}
static mut category_78: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_78),
                ))
            });
            __static
        }
    });
static mut synced_111: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_112: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
            temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_44: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_43 = std_basic_streambuf_char__std_char_traits_char__::sbumpc(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_44 = char_traits_eof_115() as i32);
                char_traits_eq_int_type_116(
                    LvalueRef::bind(&mut __tmp_43),
                    LvalueRef::bind(&mut __tmp_44),
                )
            }
        } {
            char_traits_eof_115() as i32
        } else {
            std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(this))
        };
    }
    pub unsafe fn sbumpc(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if ((*this).gptr_) != ((*this).egptr_) {
            let mut c: i32 = char_traits_to_int_type_117(LvalueRef::bind(&(*(*this).gptr_))) as i32;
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
            char_traits_to_int_type_117(LvalueRef::bind(&(*(*this).gptr_))) as i32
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
            return char_traits_to_int_type_117(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_117(LvalueRef::bind(&c)) as i32,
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
                char_traits_copy_118(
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
                    temporary!(__tmp_45 = char_traits_eof_115() as i32);
                    char_traits_eq_int_type_116(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_45))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_115() as i32;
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
                temporary!(__tmp_47 = char_traits_eof_115() as i32);
                char_traits_eq_int_type_116(
                    LvalueRef::bind(&mut __tmp_46),
                    LvalueRef::bind(&mut __tmp_47),
                )
            }
        } {
            return char_traits_eof_115() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_117(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_115() as i32;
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
                char_traits_copy_118(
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
                                char_traits_to_int_type_117(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_49 = char_traits_eof_115() as i32);
                    char_traits_eq_int_type_116(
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
        return char_traits_eof_115() as i32;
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
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (&raw mut (*this).buffer_).write(std_basic_ios_char__std_char_traits_char__::rdbuf_16(
            LvalueRef::bind(&raw const (*(*stream).__vbase_ptr)),
        ));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_4(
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
    pub unsafe fn operator_inc_6(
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
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub static mut upper_120: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_121: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_122: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_123: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_124: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_125: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_126: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_127: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_128: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_129: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_130: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_131: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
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
pub static mut table_size_132: std::cell::LazyCell<usize> =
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
        table_133_guard.init_unsafe(|| unsafe {
            let __static: std___cpp2rust_ctype_table = {
                let mut __v: std___cpp2rust_ctype_table = ZeroInitialization::zero_init();
                std___cpp2rust_ctype_table::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::put_static_value(__static);
            std::cell::LazyCell::force(&*&raw const table_133);
        });
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_133))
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
pub static mut id_53: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
pub unsafe fn __cpp2rust_widen_134(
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
pub unsafe fn __cpp2rust_from_locale_135(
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
pub unsafe fn __cpp2rust_character_136(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_135(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_137(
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
pub static mut id_57: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        __cpp2rust_widen_134(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_134(__return, c"false".as_ptr());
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
            (*this).__base.point_ = __cpp2rust_character_136(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_136(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_53: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_53,
                                __cpp2rust_grouping_137(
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
pub unsafe fn __cpp2rust_group_138(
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
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_139 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_140 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_55 = CxxAllocator::zero_init());
            basic_string_construct_141(__return, _first, _last, LvalueRef::bind(&mut __tmp_55))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_put_142(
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
        operator_bitand_67(_a, 176 as std__Ios_Fmtflags)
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
                            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , fill , ) ;
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                                LvalueRef::bind(&raw mut out),
                            );
                        }
                        padding.prefix_dec();
                    }
                }
                if (i) < ((*text).len() - 1) {
                    std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_4 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , ( & ( * text ) ) [   i   ] , ) ;
                    std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                        LvalueRef::bind(&raw mut out),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub static mut id_55: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
            operator_bitand_67(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_60(LvalueRef::bind(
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
                __cpp2rust_put_142(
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
                    operator_bitand_67(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_68(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_69(_a)
                    })
                };
                operator_bitor_68(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_68(_a, 512 as std__Ios_Fmtflags)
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
            operator_bitand_67(_a, flag)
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
            operator_bitand_67(_a, 74 as std__Ios_Fmtflags)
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
            operator_bitand_67(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_58(LvalueRef::bind(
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
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_139 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_140 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_60 = CxxAllocator::zero_init());
                basic_string_construct_141(digits, _first, _last, LvalueRef::bind(&mut __tmp_60))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_60(LvalueRef::bind(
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
                        __cpp2rust_group_138(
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
                        basic_string_insert_143(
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
                __cpp2rust_put_142(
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
            operator_bitand_67(_a, 260 as std__Ios_Fmtflags)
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
            temporary!(__tmp_65: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_65 = CxxAllocator::zero_init());
                throwing_vector_construct_144(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_65),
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
        let kinds: *const std_ctype_char_ = (use_facet_58(LvalueRef::bind(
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
                let mut __tmp_67 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_67);
                (result).push(0)
            };
            {
                let mut __tmp_68 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_68);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_60(LvalueRef::bind(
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
                let mut __tmp_69 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_69);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_70,
                        if is_hex {
                            (&raw mut __tmp_70).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_71,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_71,
                                    )
                                );
                                __cpp2rust_group_138(
                                    &raw mut __tmp_70,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_71),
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
                let mut __tmp_72 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_72);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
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
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_142(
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
            operator_bitand_67(_a, 260 as std__Ios_Fmtflags)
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
            temporary!(__tmp_74: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_74 = CxxAllocator::zero_init());
                throwing_vector_construct_144(
                    text,
                    (size as usize).wrapping_add(1_usize),
                    LvalueRef::bind(&mut __tmp_74),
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
        let kinds: *const std_ctype_char_ = (use_facet_58(LvalueRef::bind(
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
                let mut __tmp_76 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (result).pop();
                (result).push(__tmp_76);
                (result).push(0)
            };
            {
                let mut __tmp_77 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element((next).wrapping_add(1_usize)),
                    )
                };
                (result).pop();
                (result).push(__tmp_77);
                (result).push(0)
            };
            next = (next).wrapping_add(2_usize);
        }
        let mut prefix: usize = (result).len() - 1;
        let marks: *const std_numpunct_char_ = (use_facet_60(LvalueRef::bind(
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
                let mut __tmp_78 = {
                    std_ctype_char_::widen_10(
                        LvalueRef::bind(&raw const (*kinds)),
                        *(text).element(next),
                    )
                };
                (digits).pop();
                (digits).push(__tmp_78);
                (digits).push(0)
            };
            next.prefix_inc();
        }
        {
            temporary!(__tmp_80: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_79: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (result).append_chars(
                    (*temporary!(
                        __tmp_79,
                        if is_hex {
                            (&raw mut __tmp_79).write((digits).clone());
                        } else {
                            {
                                let _separator: libc::c_char = std_numpunct_char_::thousands_sep(
                                    LvalueRef::bind(&raw const (*marks)),
                                );
                                temporary!(
                                    __tmp_80,
                                    std_numpunct_char_::grouping(
                                        LvalueRef::bind(&raw const (*marks)),
                                        &raw mut __tmp_80,
                                    )
                                );
                                __cpp2rust_group_138(
                                    &raw mut __tmp_79,
                                    LvalueRef::bind(&digits),
                                    _separator,
                                    LvalueRef::bind(&mut __tmp_80),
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
                let mut __tmp_81 =
                    { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*marks))) };
                (result).pop();
                (result).push(__tmp_81);
                (result).push(0)
            };
            next.prefix_inc();
        }
        'loop_: while (next) < (end) {
            'for_body: {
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
            }
            next.prefix_inc();
        }
        return __cpp2rust_put_142(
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
static mut table_133: std::cell::LazyCell<std___cpp2rust_ctype_table> =
    std::cell::LazyCell::new(|| unsafe { libcc2rs::take_static_value() });
static table_133_guard: libcc2rs::StaticGuard = libcc2rs::StaticGuard::new();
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
    pub unsafe fn operator_not(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_basic_ios_char__std_char_traits_char__::fail(LvalueRef::bind(this));
    }
    pub unsafe fn clear(this: LvalueRef<Self>, mut state: std__Ios_Iostate) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        (*this).__base.state_ = if !(((*this).buffer_).is_null()) {
            state
        } else {
            {
                let _a: std__Ios_Iostate = state;
                operator_bitor_75(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_74(_a, _b)
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32)
        {
            {
                temporary!(__tmp_83: std_error_code = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_ios_base_failure =
                            Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                        std_ios_base_failure::constructor_2(
                            __p,
                            c"basic_ios::clear".as_ptr(),
                            LvalueRef::bind(temporary!(
                                __tmp_83 = make_error_code_62(std_io_errc_stream,)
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
                operator_bitor_75(_a, state)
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
            operator_bitand_74(_a, {
                let _a: std__Ios_Iostate = 1 as std__Ios_Iostate;
                operator_bitor_75(_a, 4 as std__Ios_Iostate)
            })
        }) as i32)
            != ((0 as std__Ios_Iostate) as i32);
    }
    pub unsafe fn bad(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_74(_a, 1 as std__Ios_Iostate)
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
    pub unsafe fn fill_20(this: LvalueRef<Self>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        let mut old: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind((this).cast_const()),
        );
        (*this).fill_ = c;
        (*this).has_fill_ = true;
        return old;
    }
    pub unsafe fn widen(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_basic_ios_char__std_char_traits_char__;
        return std_ctype_char_::widen_10(
            LvalueRef::bind(
                &raw const (*((use_facet_58(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_76(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_74(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_76(LvalueRef::bind(_a), state)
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
            operator_bitor_68(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_100)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_97)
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
            operator_bitand_67(_a, 8192 as std__Ios_Fmtflags)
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
    pub unsafe fn operator_shl_5(
        this: LvalueRef<Self>,
        mut manipulator: Option<unsafe fn(LvalueRef<std_ios_base>) -> LvalueRef<std_ios_base>>,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        (manipulator).unwrap()(LvalueRef::bind(&mut (*(*this).__vbase_ptr).__base));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_10(
        this: LvalueRef<Self>,
        mut value: u32,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_unsigned_long(
                LvalueRef::bind(this),
                value as u64,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
        );
    }
    pub unsafe fn operator_shl_11(
        this: LvalueRef<Self>,
        mut value: i64,
    ) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        return LvalueRef::bind(
            (std_basic_ostream_char__std_char_traits_char__::__insert_37_long(
                LvalueRef::bind(this),
                value,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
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
                    operator_bitand_67(_a, 176 as std__Ios_Fmtflags)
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
                    temporary!(__tmp_84: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_84 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_85 = char_traits_eof_115() as i32);
                        char_traits_eq_int_type_116(
                            LvalueRef::bind(&mut __tmp_84),
                            LvalueRef::bind(&mut __tmp_85),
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
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_86: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_86 = {
                                let __object = &raw const ( * ((use_facet_59 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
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
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_87: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_87 = {
                                let __object = &raw const ( * ((use_facet_59 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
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
pub unsafe fn operator_shl_145(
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
pub unsafe fn operator_shl_146(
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
            let _n: isize = (char_traits_length_147(text) as usize) as isize;
            std_basic_ostream_char__std_char_traits_char__::__put_text(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__,
    );
}
pub unsafe fn operator_shl_148(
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
                        operator_bitand_67(_a, 4096 as std__Ios_Fmtflags)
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
                    operator_bitor_75(_a, 4 as std__Ios_Iostate)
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
            temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_88 = char_traits_eof_115() as i32);
                char_traits_eq_int_type_116(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_88))
            }
        };
    }
    pub unsafe fn __skip_spaces(this: LvalueRef<Self>) -> std__Ios_Iostate {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let kinds: *const std_ctype_char_ = (use_facet_58(LvalueRef::bind(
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
                char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char,
            ))
        {
            c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*this).__vbase_ptr),
                ))),
            ));
        }
        return if std_basic_istream_char__std_char_traits_char__::__is_end(c) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut eofbit_98)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_100)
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
    pub unsafe fn __get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_(
        this: LvalueRef<Self>,
        mut n: isize,
        mut start: FnPtr<fn()>,
        mut put: FnPtr<fn(libc::c_char)>,
    ) -> bool {
        let this = this.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
        let mut state: std__Ios_Iostate = 0 as std__Ios_Iostate;
        let mut read: isize = 0_isize;
        object!(
            ok,
            std_basic_istream_char__sentry::constructor_1(LvalueRef::bind(&mut (*this)), false)
        );
        if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            match ::libcc2rs::catch::<()>(&["..."], || unsafe {
                start.call();
                let kinds: *const std_ctype_char_ = (use_facet_58(LvalueRef::bind(
                    (std_ios_base::_M_getloc(LvalueRef::bind(
                        &raw const (*(*this).__vbase_ptr).__base,
                    )))
                    .as_ptr() as *const std_locale,
                )))
                .as_ptr()
                    as *const std_ctype_char_;
                let mut c: i32 =
                    std_basic_streambuf_char__std_char_traits_char__::sgetc(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ));
                'loop_: while ((read) < (n))
                    && (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
                    && (!(std_ctype_char_::is_2(
                        LvalueRef::bind(&raw const (*kinds)),
                        8192 as u16,
                        char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char,
                    )))
                {
                    put.call(char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char);
                    read.prefix_inc();
                    c = std_basic_streambuf_char__std_char_traits_char__::snextc(LvalueRef::bind(
                        &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(
                            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
                        )),
                    ));
                }
                if ((read) < (n)) && (std_basic_istream_char__std_char_traits_char__::__is_end(c)) {
                    state = 2 as std__Ios_Iostate;
                }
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
            if (read) == (0_isize) {
                {
                    let _a: *mut std__Ios_Iostate = &mut state;
                    operator_bitor_assign_76(LvalueRef::bind(_a), 4 as std__Ios_Iostate)
                };
            }
            if (state as i32) != ((0 as std__Ios_Iostate) as i32) {
                std_basic_ios_char__std_char_traits_char__::setstate(
                    LvalueRef::bind(&raw mut (*(*this).__vbase_ptr)),
                    state,
                );
            }
        }
        return if std_basic_istream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
            true
        } else {
            false
        };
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
                    temporary!(__tmp_89: libc::c_char = ZeroInitialization::zero_init());
                    (!(std_basic_istream_char__std_char_traits_char__::__is_end(c)))
                        && (!({
                            temporary!(
                                __tmp_89 = char_traits_to_char_type_119(LvalueRef::bind(&c),)
                                    as libc::c_char
                            );
                            char_traits_eq_149(
                                LvalueRef::bind(&mut __tmp_89),
                                LvalueRef::bind(&delimiter),
                            )
                        }))
                } {
                    {
                        let mut __tmp_90 =
                            { char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char };
                        (*text).pop();
                        (*text).push(__tmp_90);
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
                    operator_bitor_assign_76(LvalueRef::bind(_a), 4 as std__Ios_Iostate)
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
pub unsafe fn operator_shr_150(
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
    text: LvalueRef<Vec<libc::c_char>>,
) -> LvalueRef<std_basic_istream_char__std_char_traits_char__> {
    let in_ = in_.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    let text = text.as_ptr() as *mut Vec<libc::c_char>;
    let mut n: isize =
        std_ios_base::width_11(LvalueRef::bind(&raw const (*(*in_).__vbase_ptr).__base));
    {
        let __object = &raw mut (*in_);
        let _start: FnPtr<fn()> = lambda!(
            {
                let text: *mut Vec<libc::c_char> = text;
            },
            || {
                {
                    (*text).clear();
                    (*text).push(0)
                };
            }
        );
        let _put: FnPtr<fn(libc::c_char)> = lambda!(
            {
                let text: *mut Vec<libc::c_char> = text;
            },
            |mut c: libc::c_char| {
                {
                    let mut __tmp_91 = { c };
                    (*text).pop();
                    (*text).push(__tmp_91);
                    (*text).push(0)
                };
            }
        );
        std_basic_istream_char__std_char_traits_char__::__get_word_41_class__lambda_at_istream_718_1__class__lambda_at_istream_718_1_ ( LvalueRef::bind(__object) ,   if   ( n ) > ( 0_isize )   {   n as i64   } else { <i64 >::MAX } as isize   , _start , _put , )
    };
    return LvalueRef::bind(in_);
}
pub unsafe fn getline_151(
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
static mut kWords_152: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe {
    (if (8_u64) == (0_u64) {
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
        (&raw mut (*this).words_).write([if (8_u64) < (64_u64) {
            (value)
                & ((((1_u64) << ((8_u64 as u64).wrapping_rem(64_u64))) as u64).wrapping_sub(1_u64))
        } else {
            value
        }]);
    }
    pub unsafe fn __get(this: LvalueRef<Const<Self>>, mut pos: usize) -> bool {
        let this = this.as_ptr() as *const std_bitset_8_;
        return ((((*this).words_[(pos).wrapping_div(64_usize)])
            >> ((pos).wrapping_rem(64_usize)))
            & (1_u64))
            != (0_u64);
    }
    pub unsafe fn to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut zero: libc::c_char,
        mut one: libc::c_char,
    ) {
        let this = this.as_ptr() as *const std_bitset_8_;
        let mut str: Vec<libc::c_char> = vec![zero; (8_u64 as usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_str = DestroyGuard::new(&raw mut str);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (8_u64 as usize) {
                'for_body: {
                    if std_bitset_8_::__get(LvalueRef::bind(this), i) {
                        str[(((8_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64))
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
pub unsafe fn operator_shl_153(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    set: LvalueRef<Const<std_bitset_8_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let set = set.as_ptr() as *const std_bitset_8_;
    let facet: *const std_ctype_char_ = {
        temporary!(__tmp_92: std_locale = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_92,
                std_ios_base::getloc(
                    LvalueRef::bind(&raw const (*(*os).__vbase_ptr).__base),
                    &raw mut __tmp_92,
                )
            );
            use_facet_58(LvalueRef::bind(&mut __tmp_92))
        })
        .as_ptr() as *const std_ctype_char_
    };
    return LvalueRef::bind({
        temporary!(__tmp_93: Vec<libc::c_char> = ZeroInitialization::zero_init());
        & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = os ; temporary!(__tmp_93,   { let __object = &raw const ( * set ) ; let _zero: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '0' as libc::c_char   , ) ; let _one: libc::c_char  = std_ctype_char_::widen_10 ( LvalueRef::bind(&raw const ( * facet ) ) ,   '1' as libc::c_char   , ) ; std_bitset_8_::to_string_30_char_struct_std_char_traits_char__class_std_allocator_char_ ( LvalueRef::bind(__object) , &raw mut __tmp_93 , _zero , _one , ) }   ); operator_shl_148 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_93 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , }
impl std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: LvalueRef<Const<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >>, ) { let other =  other.as_ptr() as *const std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; (&raw mut (*this).callable_).write(std::ptr::null_mut() ); if ! ( ( ( * other ) . callable_ ).is_null() ) { ( * this ) . callable_ = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual ( LvalueRef::bind(&raw const ( * ( ( * other ) . callable_ ) .cast_const() ) ) , ) ;
} } pub unsafe fn constructor_4(this: *mut Self, other: RvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ >, ) { let other =  other.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; (&raw mut (*this).callable_).write(( * other ) . callable_ ); ( * other ) . callable_ = std::ptr::null_mut() ;
} pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this =  this.as_ptr() as *const std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; if ( ( * this ) . callable_ ).is_null() { throwing___throw_bad_function_call_154 ( ) ;
} std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual ( LvalueRef::bind(&raw mut ( * ( * this ) . callable_ ) ) , __return , args , ) ;
return ;
;
} pub unsafe fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this =  this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; let mut callable : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ = std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( RvalueRef ::bind ( f ) , ) ;
;
;
{ let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p =  __p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
( * this ) . callable_ = callable ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( this: LvalueRef<Self> , f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this =  this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; let mut callable : *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ = std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( RvalueRef ::bind ( f ) , ) ;
;
;
{ let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p =  __p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
( * this ) . callable_ = callable ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} unsafe fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21_ ( f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; ;
;
{ } return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_   ;
} unsafe fn make_17_class__lambda_at_program_virtual_machine_cpp_160_21__2 ( f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; ;
;
{ } return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_2(__p, RvalueRef::bind(f )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_   ;
} }
impl Destructible for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__  ; { let __p = ( * this ) . callable_ ; if !__p.is_null() { let __p =  __p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } } ;
} }
impl Default for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { fn default() -> Self { unsafe { std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { callable_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub __vptr: VPtr<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable>, }
pub struct std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable { pub __type: TypeInfo, pub __cast: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , ::std::any::TypeId) -> *mut (), pub __delete: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), pub __destroy: unsafe fn(*mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ), pub call: unsafe fn(LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, *mut Vec<libc::c_char> ,*const ::libc::c_void ) , pub clone: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , pub type_: unsafe fn(LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >>, }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St24__cpp2rust_callable_baseINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJPKvEE"),__cast: |__this, __type| unsafe { let __p = __this; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |_| pure_virtual_call(),__destroy: |_| pure_virtual_call(),call: |__this, __a0,__a1,| pure_virtual_call(),clone: |__this, | pure_virtual_call(),type_: |__this, | pure_virtual_call(),}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { let __f = (*(this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().call; __f(this, __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().clone; __f(this, ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { let __f = (*(this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ )).__vptr.get().type_; __f(this, ) } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) { let __p =  __p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __p =  __p as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } }
impl Destructible for std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; (&raw mut (*this).__vptr).write(VPtr::new(&std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); } unsafe fn delete_object(this: *mut Self) { Self::delete_virtual(this) } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , f_ : FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>(c"St19__cpp2rust_callableIZN8Registry3regIiZ4mainE3$_0EERS0_T0_EUlPKvE_NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEJS6_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >>, ) { let f =  f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; { ( * this ) . f_ .call ( __return , args , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; return LvalueRef ::bind (  (type_info_of_155 ( c"ZN8Registry3regIiZ4mainE3$_0EERS_T0_EUlPKvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub __base : std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ , f_ : FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> , }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { const __VTABLE_0: std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable = std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__VTable {__type: TypeInfo::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>(c"St19__cpp2rust_callableIZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS0_T0_EUlPKvE_S7_JSC_EE"),__cast: |__this, __type| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; if __type == ::std::any::TypeId::of::<()>() { return __p.cast(); }if __type == ::std::any::TypeId::of::<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>() { return __p.cast(); } ::core::ptr::null_mut() },__delete: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)); ::std::mem::drop(Box::from_raw(__p)); },__destroy: |__this| unsafe { let __p =  derived_ptr!(__this, std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) },call: |__this, __a0,__a1,| unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::call(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ), __a0,__a1,) },clone: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::clone(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ), ) },type_: |__this, | unsafe { std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::type_(LvalueRef::bind( derived_ptr!( __this.as_ptr() as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  , std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2, __base) as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ), ) },}; pub unsafe fn call_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>, __a0: *mut Vec<libc::c_char> ,__a1: *const ::libc::c_void ,) { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::call_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), __a0,__a1,) } pub unsafe fn clone_virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::clone_virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  , __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) } pub unsafe fn type__virtual(this: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>>, )  -> LvalueRef<Const<std_type_info >> { std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::type__virtual(LvalueRef::bind( base_ptr!( this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  , __base) as *const std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ), ) } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn delete_virtual(__p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 ) { let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__delete; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2>) { let __p =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; let __p =  base_ptr!(__p, __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_  ; let __f = (*__p).__vptr.get().__destroy; __f(__p); } }
impl std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 { pub unsafe fn constructor_1(this: *mut Self, f: LvalueRef<Const<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >>, ) { let f =  f.as_ptr() as *const FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .copy_from() ); } pub unsafe fn constructor_2(this: *mut Self, f: RvalueRef<FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> >, ) { let f =  f.as_ptr() as *mut FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)>  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * f ) .move_from() ); } pub unsafe fn call ( this: LvalueRef<Self> , __return: *mut Vec<libc::c_char> , mut args : *const ::libc::c_void , ) { let this =  this.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; { ( * this ) . f_ .call ( __return , args , ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn clone ( this: LvalueRef<Const<Self>> , ) -> *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_ { let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; return  base_ptr!({ let __p: *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  = Box::leak(Box::new(<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >::zero_init())); std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::constructor_1(__p, LvalueRef::bind(& ( * this ) . f_ )) ;
__p } , __base) as *mut std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_   ;
} pub unsafe fn type_ ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_type_info >> { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; return LvalueRef ::bind (  (type_info_of_155 ( c"ZN8Registry3regINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEZ4mainE3$_0EERS_T0_EUlPKvE_" .as_ptr() , ) ).as_ptr() as *const std_type_info   ) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .copy_from() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2 >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2  ; std___cpp2rust_callable_base_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); (&raw mut (*this).__base.__vptr).write(VPtr::new(&std___cpp2rust_callable__lambda_at_program_virtual_machine_cpp_160_21___std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__2::__VTABLE_0)); (&raw mut (*this).f_).write(( * _a0 ) . f_ .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value =  value.as_ptr() as *const (Vec<libc::c_char>, Op)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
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
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___ { pub unsafe fn key ( value: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> LvalueRef<Const<std_type_index >> { let value =  value.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub __node_ : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, Op)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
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
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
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
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ = ( * this ) . __node_ ;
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
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = ( * this ) . __node_ ; __cpp2rust_delete_14 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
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
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >::default() , } } } }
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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).node));
 } }); } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >::default() , } } } }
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
        basic_string_get_allocator_156(&raw mut (*this).allocator_, LvalueRef::bind(text));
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
    pub unsafe fn str_21(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        __return.write(
            std::slice::from_raw_parts(
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_37(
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
            return char_traits_eof_115() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_115() as i32;
        }
        return char_traits_to_int_type_117(LvalueRef::bind(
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
            return char_traits_eof_115() as i32;
        }
        if {
            temporary!(__tmp_94: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_94 = char_traits_eof_115() as i32);
                char_traits_eq_int_type_116(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_94))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_157(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_95: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_95 = char_traits_to_char_type_119(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_149(
                    LvalueRef::bind(&mut __tmp_95),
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
            return char_traits_eof_115() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char;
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
            return char_traits_eof_115() as i32;
        }
        if {
            temporary!(__tmp_96: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_96 = char_traits_eof_115() as i32);
                char_traits_eq_int_type_116(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_96))
            }
        } {
            return char_traits_not_eof_157(LvalueRef::bind(&c)) as i32;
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
                    temporary!(__tmp_97: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_97 = (*this).buffer_)).bind_parameter_object(),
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
                throwing_vector_resize_158(LvalueRef::bind(_self_), _n)
            });
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__set_pointers(
                LvalueRef::bind(this),
                read,
                written,
            );
        }
        (*std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) = char_traits_to_char_type_119(LvalueRef::bind(&c)) as libc::c_char;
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
            operator_bitand_72(_a, bit)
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
                std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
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
    unsafe fn __data_36(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        return if !(((*this).buffer_).is_null()) {
            (*this).buffer_
        } else {
            ((*this).data_).data()
        };
    }
    unsafe fn __data_37(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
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
            std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__data_36(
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
            temporary!(__tmp_98: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_98 = CxxAllocator::zero_init());
                throwing_vector_construct_144(
                    data,
                    if (n) < (1_usize) { 1_usize } else { n },
                    LvalueRef::bind(&mut __tmp_98),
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
                        operator_bitor_73(_a, 1 as std__Ios_Openmode)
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
                operator_bitor_73(_a, 8 as std__Ios_Openmode)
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
    pub unsafe fn str_18(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *const std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__;
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::str_21(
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
pub unsafe fn operator_shl_159(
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
pub unsafe fn setw_160(mut width: i32) -> std___cpp2rust_set_width {
    return std___cpp2rust_set_width { width: width };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_set_fill_char_ {
    pub fill: libc::c_char,
}
pub unsafe fn operator_shl_161(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    value: LvalueRef<Const<std___cpp2rust_set_fill_char_>>,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let value = value.as_ptr() as *const std___cpp2rust_set_fill_char_;
    std_basic_ios_char__std_char_traits_char__::fill_20(
        LvalueRef::bind(&raw mut (*(*out).__vbase_ptr)),
        (*value).fill,
    );
    return LvalueRef::bind(out);
}
pub unsafe fn setfill_162(mut fill: libc::c_char) -> std___cpp2rust_set_fill_char_ {
    return std___cpp2rust_set_fill_char_ { fill: fill };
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
pub static mut __cpp2rust_cout_buffer_163: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_163),
            ))
        });
        __static
    }
});
pub static mut cout_165: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_163,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_165),
                ))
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) { let args =  args.as_ptr() as *const (Vec<libc::c_char>, Op)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, Op) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Op)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<libc::c_char> >, ) { let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(std::mem::replace( &mut ( * key )  , vec![0]) ) ;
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct( &raw mut (*this).value , ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) { let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i32) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_rvalue(),)) ;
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct( &raw mut (*this).value , ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) { let args =  args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) { let args =  args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( &raw mut (*this).value , ((args ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: RvalueRef<std_type_index >, ) { let key =  key.as_ptr() as *mut std_type_index  ; (&raw mut (*this).__base).write(<std___cpp2rust_tree_link >::default() ); { (&raw mut (*&raw mut (*this).value).0).write(  * key   ) ;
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
impl std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >>, ) { let _a0 =  _a0.as_ptr() as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct( &raw mut (*this).value , ((& ( * _a0 ) . value ).bind_lvalue_const(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); Constructor::construct( &raw mut (*this).value , ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).value));
 } }); } }
pub unsafe fn __cpp2rust_tree_next_166(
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
pub unsafe fn __cpp2rust_tree_previous_167(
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
pub unsafe fn __cpp2rust_tree_replace_168(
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
pub unsafe fn __cpp2rust_tree_rotate_left_169(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_168(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_170(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_168(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_171(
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
                __cpp2rust_tree_rotate_left_169(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_170(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_170(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_169(header, grandparent);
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
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, Op) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, Op) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value as *mut (Vec<libc::c_char>, Op)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, Op) ; type Pointer = *mut (Vec<libc::c_char>, Op) ; type Reference = LvalueRef<(Vec<libc::c_char>, Op) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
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
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (Vec<libc::c_char>, i32) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ ) ) . value as *mut (Vec<libc::c_char>, i32)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) > { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ; return   & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)   ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ; ( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ; let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ =   * this   ;
;
;
( * this ) . __link_ = __cpp2rust_tree_next_166 ( ( * this ) . __link_ , ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { fn default() -> Self { unsafe { std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { __link_ : std::ptr::null_mut() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ; (&raw mut (*this).__link_).write(( * other ) . __link_ ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_
{
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) { let this =  this.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  ; return (   &raw mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)   ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { type DifferenceType = isize ; type ValueType = (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Pointer = *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ; type Reference = LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_172(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_173(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_174(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_175(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  ;
    return ((*a).__link_) == ((*b).__link_);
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
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_99: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = & position ; temporary!(__tmp_99 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_172 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_99 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_100: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_100 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Op) ) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_167 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_171 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; { return { temporary!(__tmp_101: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_101, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_101 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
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
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___enum_Op__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, Op) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, Op)  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___enum_Op_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, Op) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, Op)  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_27 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, Op)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, Op)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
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
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_16 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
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
} pub unsafe fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_102: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_102 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_174 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_102 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_103: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_103 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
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
} previous = __cpp2rust_tree_previous_167 ( parent , ) ;
} return if std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_171 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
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
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; { return { temporary!(__tmp_104: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_104, std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_104 , node , ) )   ).0 } ;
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
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Vec<libc::c_char>, i32) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *const (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i32) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i32)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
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
} unsafe fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_28 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i32)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i32)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { header_ : *mut std___cpp2rust_tree_link , size_ : usize , compare_ : std_less_std_type_index_ , allocator_ : CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)> , }
impl std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_type_index_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
 } }); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn end_22 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn find_57 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let key =  key.as_ptr() as *const std_type_index  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__find_83_class_std_type_index ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<std_type_index >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let key =  key.as_ptr() as *const std_type_index  ; return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_81_class_std_type_index ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; if   { let _a: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_105: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = & position ; temporary!(__tmp_105 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_175 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_105 ) , ) }   ) } { 'for_body: { { temporary!(__tmp_106: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_106 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_21 ( LvalueRef::bind(this ) , ) ) )) ;
__v } ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ) ) , ) ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<std_type_index >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) , ) ).as_ptr() as *const std_type_index   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_167 ( parent , ) ;
} return if std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ) ;
;
;
__cpp2rust_tree_insert_171 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr___::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const std_type_index   ) , ) ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ , mut node : *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; { return { temporary!(__tmp_107: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_107, std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_107 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____, __base) as *const std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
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
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_struct_std___cpp2rust_mapped_class_std_type_index ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<std_type_index >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *mut std_type_index  ; return __cpp2rust_new_node_5 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , RvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_77_const_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >>, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let args =  args.as_ptr() as *const (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_struct_std_pair_const_class_std_type_index__class_std_function_class_std_basic_string_char___const_void_ptr____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >, ) -> *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let args =  args.as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} unsafe fn __find_83_class_std_type_index ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_type_index >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let key =  key.as_ptr() as *const std_type_index  ; let mut bound : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__lower_bound_81_class_std_type_index ( LvalueRef::bind(this ) , LvalueRef ::bind ( key ) , ) ;
;
;
return if (   ( bound ) == ( ( * this ) . header_ )   ) || ( std_less_std_type_index_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__key ( ( bound ) .cast_const() , ) ).as_ptr() as *const std_type_index   ) , ) ) { ( * this ) . header_ } else { bound } ;
} }
impl Destructible for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_29 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_23 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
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
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<Op > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_108: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_108, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_108 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::__try_emplace_17_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_17_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_109: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__  =   { temporary!(__tmp_109 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_109 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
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
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; return LvalueRef ::bind ( { temporary!(__tmp_110: (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_110, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_110 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_56 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if { temporary!(__tmp_111: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_  = & position ; temporary!(__tmp_111 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_21 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ); operator_eq_174 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_111 ) , ) }   } { throwing___throw_out_of_range_176 ( c"map::at" .as_ptr() , ) ;
} return LvalueRef ::bind ( & mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(&raw const position ) , )   ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::__try_emplace_17_class_std_basic_string_char_ ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_17_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_, bool) , key: RvalueRef<Vec<libc::c_char> >, ) { let this =  this.as_ptr() as *mut std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  ; let key =  key.as_ptr() as *mut Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_112: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  =   { temporary!(__tmp_112 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_112 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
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
impl std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_1(&raw mut (*this).__base) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<std_type_index >, ) -> LvalueRef<std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ > { let this =  this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let key =  key.as_ptr() as *mut std_type_index  ; return LvalueRef ::bind ( { temporary!(__tmp_113: (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) = ZeroInitialization::zero_init());& mut (  * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ :: operator_arrow ( LvalueRef::bind(& ( *temporary!(__tmp_113, std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::try_emplace_10 ( LvalueRef::bind(this ) , &raw mut __tmp_113 , RvalueRef ::bind ( key ) , ) )   ).0 ) , )   ).1 } ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >>, ) { let _a0 =  _a0.as_ptr() as *const std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
let _unwind = ::libcc2rs::UnwindGuard::new({ let this = this.clone(); move || { Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
 } }); } pub unsafe fn try_emplace_10 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , key: RvalueRef<std_type_index >, ) { let this =  this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let key =  key.as_ptr() as *mut std_type_index  ; std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::__try_emplace_17_class_std_type_index ( LvalueRef::bind(this ) , __return , RvalueRef ::bind ( key ) , ) ;
return ;
;
} unsafe fn __try_emplace_17_class_std_type_index ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_, bool) , key: RvalueRef<std_type_index >, ) { let this =  this.as_ptr() as *mut std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____  ; let key =  key.as_ptr() as *mut std_type_index  ; let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__unique_parent ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::lower_bound_60 ( LvalueRef::bind(&raw mut ( * this ) . __base ) , LvalueRef ::bind ( key ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_114: std___cpp2rust_mapped = ZeroInitialization::zero_init());(   { let __object = &raw mut ( * this ) . __base ; let _node: *mut std___cpp2rust_tree_node_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____  =   { temporary!(__tmp_114 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__new_77_struct_std___cpp2rust_mapped_class_std_type_index ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_114 ) , RvalueRef ::bind ( key ) , ) }   ; std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) } ) ;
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
        let info = info.as_ptr() as *const std_type_info;
        (&raw mut (*this).info_).write(info);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_index;
        return std_type_info::name(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_index;
        return std_type_info::hash_code(LvalueRef::bind(&raw const (*(*this).info_)));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_eq(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        if {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::operator_eq(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        } {
            return libcc2rs::STRONG_ORDERING_EQUAL;
        }
        return if {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        } {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_GREATER
        };
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*other).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*this).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
        return {
            let _other: *const std_type_info = &(*(*this).info_);
            std_type_info::before(
                LvalueRef::bind(&raw const (*(*other).info_)),
                LvalueRef::bind(_other),
            )
        };
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_index>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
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
        let this = this.as_ptr() as *const std_type_index;
        let other = other.as_ptr() as *const std_type_index;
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
pub unsafe fn operator_shl_177(
    os: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut o: Op,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let os = os.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    return LvalueRef::bind(
        &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = os;
            operator_shl_146(
                LvalueRef::bind(_out),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut n_178))[(o as i32) as usize],
            )
        })
        .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__)),
    );
}
static mut n_178: std::cell::LazyCell<[*const libc::c_char; 12]> =
    std::cell::LazyCell::new(|| unsafe {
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
            let __p = derived_ptr!(__this, VmError, __base.__base) as *mut VmError;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<VmError>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, VmError, __base.__base) as *mut VmError;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, VmError, __base.__base) as *mut VmError;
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
impl VmError {
    unsafe fn delete_virtual(__p: *mut VmError) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl VmError {
    unsafe fn destroy_virtual(this: LvalueRef<VmError>) {
        let __p = this.as_ptr() as *mut VmError;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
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
        let m = m.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_116: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_115 = {
                        let mut __s = {
                            let mut __tmp2 = (*m).clone();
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
                                __tmp_116 =
                                    u64::format_into(pc as u64, &mut std::fmt::NumBuffer::new())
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
        let this = this.as_ptr() as *const VmError;
        return (*this).pc_;
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<VmError>>) {
        let _a0 = _a0.as_ptr() as *const VmError;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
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
        let _a0 = _a0.as_ptr() as *mut VmError;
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
    out_: *mut std_basic_ostream_char__std_char_traits_char__,
    pc_: usize,
    run_: bool,
}
impl Vm {
    unsafe fn pop(this: LvalueRef<Self>) -> i64 {
        let this = this.as_ptr() as *mut Vm;
        if ((*this).st_).empty() {
            {
                temporary!(__tmp_117: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut VmError = Box::leak(Box::new(<VmError>::zero_init()));
                        VmError::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_117 = std::slice::from_raw_parts(
                                    c"underflow".as_ptr(),
                                    (0..)
                                        .take_while(|&i| *(c"underflow".as_ptr()).add(i) != 0)
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            )),
                            (*this).pc_,
                        );
                        __p
                    },
                    "VmError",
                    [
                        ("7VmError", |__p| Box::new(__p)),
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
        let mut v: i64 = *((*this).st_).back();
        CxxVector::pop_back((&mut (*this).st_).bind_lvalue());
        return v;
    }
    unsafe fn push(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        CxxVector::push_back((&mut (*this).st_).bind_lvalue(), a as i64);
    }
    unsafe fn jmp(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        (*this).pc_ = a as usize;
    }
    unsafe fn jz(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        if !(Vm::pop(LvalueRef::bind(this)) != 0) {
            (*this).pc_ = a as usize;
        }
    }
    unsafe fn load(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        CxxVector::push_back(
            (&mut (*this).st_).bind_lvalue(),
            *((array_at_180(LvalueRef::bind(&mut (*this).mem_), a as usize)).as_ptr() as *mut i64),
        );
    }
    unsafe fn store(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        (*((array_at_180(LvalueRef::bind(&mut (*this).mem_), a as usize)).as_ptr() as *mut i64)) =
            Vm::pop(LvalueRef::bind(this));
    }
    unsafe fn print(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_ptr() as *mut Vm;
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let __object = &raw mut (*(*this).out_);
                let _value: i64 = Vm::pop(LvalueRef::bind(this));
                std_basic_ostream_char__std_char_traits_char__::operator_shl_11(
                    LvalueRef::bind(__object),
                    _value,
                )
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_145(LvalueRef::bind(_out), ' ' as libc::c_char)
        };
    }
    unsafe fn call(this: LvalueRef<Self>, mut a: i32) {
        let this = this.as_ptr() as *mut Vm;
        CxxVector::push_back((&mut (*this).calls_).bind_lvalue(), (*this).pc_ as u64);
        (*this).pc_ = a as usize;
    }
    unsafe fn ret(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_ptr() as *mut Vm;
        (*this).pc_ = (*((*this).calls_).back()) as usize;
        CxxVector::pop_back((&mut (*this).calls_).bind_lvalue());
    }
    unsafe fn halt(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_ptr() as *mut Vm;
        (*this).run_ = false;
    }
    pub unsafe fn constructor_1(
        this: *mut Self,
        o: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    ) {
        let o = o.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        Constructor::construct(&raw mut (*this).st_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).st_));
            }
        });
        Constructor::construct(&raw mut (*this).calls_, ());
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
        let this = this.as_ptr() as *mut Vm;
        let p = p.as_ptr() as *const CxxVector<Insn>;
        {
            (*this).pc_ = 0_usize;
            (*this).run_ = true
        };
        'loop_: while ((*this).run_) && (((*this).pc_) < ((*p).size())) {
            let mut __decomp_181: Insn = *match ({ (*this).pc_.postfix_inc() },) {
                (mut __tmp_118,) => &*(*p).element(__tmp_118),
            };
            (*std::cell::LazyCell::force_mut(&mut *&raw mut table__179))[__decomp_181.op as usize]
                .call(LvalueRef::bind(&mut (*this)), __decomp_181.arg);
        }
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<Vm>) {
        let _a0 = _a0.as_ptr() as *mut Vm;
        Constructor::construct(&raw mut (*this).st_, ((&mut (*_a0).st_).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).st_));
            }
        });
        Constructor::construct(
            &raw mut (*this).calls_,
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
        let this = this.as_ptr() as *mut Vm;
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_119: std_plus_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                std_plus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(&(*(temporary!(__tmp_119 = <std_plus_void_>::default())))),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                ),
            )
        };
    }
    unsafe fn bin_2_struct_std_minus_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_ptr() as *mut Vm;
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_120: std_minus_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                std_minus_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(&(*(temporary!(__tmp_120 = <std_minus_void_>::default())))),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                ),
            )
        };
    }
    unsafe fn bin_2_struct_std_multiplies_void_(this: LvalueRef<Self>, mut _a0: i32) {
        let this = this.as_ptr() as *mut Vm;
        let mut b: i64 = Vm::pop(LvalueRef::bind(this));
        let mut a: i64 = Vm::pop(LvalueRef::bind(this));
        {
            temporary!(__tmp_121: std_multiplies_void_ = ZeroInitialization::zero_init());
            CxxVector::push_back(
                (&mut (*this).st_).bind_lvalue(),
                std_multiplies_void_::operator_call_1_long_ref_long_ref(
                    LvalueRef::bind(
                        &(*(temporary!(__tmp_121 = <std_multiplies_void_>::default()))),
                    ),
                    LvalueRef::bind(&mut a),
                    LvalueRef::bind(&mut b),
                ),
            )
        };
    }
}
static mut table__179: std::cell::LazyCell<
    [MemberFunctionPointer<Option<unsafe fn(LvalueRef<Vm>, i32)>>; 12],
> = std::cell::LazyCell::new(|| unsafe {
    [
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
    ]
});
pub unsafe fn assemble_182(
    __return: *mut CxxVector<Insn>,
    in_: LvalueRef<std_basic_istream_char__std_char_traits_char__>,
) {
    let in_ = in_.as_ptr() as *mut std_basic_istream_char__std_char_traits_char__;
    object!(ops, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___::constructor_1());
    {
        let mut i: i32 = 0;
        'loop_: while (i) <= (Op_Halt as i32) {
            'for_body: {
                object!(os, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1());
                {
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut os.__base;
                    operator_shl_177(LvalueRef::bind(_os), (i) as Op)
                };
                {
                    temporary!(__tmp_122: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ( * ((  { let __object = &raw mut ops ; temporary!(__tmp_122, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_18 ( LvalueRef::bind(&raw const os ) , &raw mut __tmp_122 , ) ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_122 ) , ) }   ).as_ptr() as *mut Op ) ) =   ( i ) as Op
                };
            }
            i.prefix_inc();
        }
    }
    object!(labels, std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_1());
    object!(fix, CxxVector<(u64, Vec<libc::c_char>)>, |fix| {
        Constructor::construct(fix, ())
    });
    object!(p, CxxVector<Insn>, |p| Constructor::construct(p, ()));
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    let mut no: i32 = 0;
    'loop_: while std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
        &raw const (*(*((getline_151(LvalueRef::bind(in_), LvalueRef::bind(&mut line))).as_ptr()
            as *mut std_basic_istream_char__std_char_traits_char__))
            .__vbase_ptr),
    )) {
        no.prefix_inc();
        {
            let mut c: usize = (line).find_chars(&[';' as libc::c_char], 0_usize);
            if (c) != (usize::MAX) {
                throwing_basic_string_erase_183(LvalueRef::bind(&mut line), c, usize::MAX);
            }
        }
        object!(ls, std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(LvalueRef::bind(& line ),  8 as std__Ios_Openmode   ));
        let mut w: Vec<libc::c_char> = vec![0];
        let _dtor_w = DestroyGuard::new(&raw mut w);
        if std_basic_ios_char__std_char_traits_char__::operator_not(LvalueRef::bind(
            &raw const (*(*(({
                let _in_: *mut std_basic_istream_char__std_char_traits_char__ = &mut ls.__base;
                operator_shr_150(LvalueRef::bind(_in_), LvalueRef::bind(&mut w))
            })
            .as_ptr()
                as *mut std_basic_istream_char__std_char_traits_char__))
                .__vbase_ptr),
        )) {
            continue 'loop_;
        }
        if ((*{
            let __n = (w).len() - 2;
            &mut (w)[__n]
        }) as i32)
            == ((':' as libc::c_char) as i32)
        {
            {
                temporary!(__tmp_123: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( * ((  { let __object = &raw mut labels ; temporary!(__tmp_123,   { let _self_: *const Vec<libc::c_char>  = & w ; let _n: usize  = (  (w ).len() - 1  ) . wrapping_sub ( 1_usize ) ; throwing_basic_string_substr_49 ( &raw mut __tmp_123 , LvalueRef ::bind ( _self_ ) , 0_usize , _n , ) }   ); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_123 ) , ) }   ).as_ptr() as *mut i32 ) ) =   ( (p ).size() ) as i32
            };
            continue 'loop_;
        }
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::find_56 ( LvalueRef::bind(&raw mut ops . __base ) , LvalueRef ::bind ( & w ) , ) ;
        if {
            temporary!(__tmp_124: std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_  = & it ;
                temporary!(__tmp_124 = std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op____true_::end_21 ( LvalueRef::bind(&raw mut ops . __base ) , ) );
                operator_eq_172(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_124))
            }
        } {
            {
                temporary!(__tmp_126: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_125: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ::libcc2rs::throw_unsafe(
                    {
                        let __p: *mut std_invalid_argument =
                            Box::leak(Box::new(<std_invalid_argument>::zero_init()));
                        std_invalid_argument::constructor_1(
                            __p,
                            LvalueRef::bind(temporary!(
                                __tmp_125 = {
                                    let mut __s = {
                                        let mut __tmp2 = {
                                            let mut __s = ::std::slice::from_raw_parts(
                                                c"line ".as_ptr(),
                                                libc::strlen(c"line ".as_ptr()),
                                            )
                                            .to_vec();
                                            __s.extend_from_slice(
                                                &(*temporary!(
                                                    __tmp_126 = i32::format_into(
                                                        no,
                                                        &mut std::fmt::NumBuffer::new()
                                                    )
                                                    .bytes()
                                                    .map(|__b| __b as libc::c_char)
                                                    .chain([0])
                                                    .collect::<Vec<_>>()
                                                )),
                                            );
                                            __s
                                        };
                                        __tmp2.pop();
                                        __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                            c": ".as_ptr(),
                                            (0..)
                                                .position(|i| *(c": ".as_ptr()).add(i) == 0)
                                                .unwrap(),
                                        ));
                                        __tmp2.push(0);
                                        __tmp2
                                    };
                                    __s.append_chars((w).chars());
                                    __s
                                }
                            )),
                        );
                        __p
                    },
                    "std::invalid_argument",
                    [
                        ("St16invalid_argument", |__p| Box::new(__p)),
                        ("St11logic_error", |__p| {
                            Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
                        }),
                        ("St9exception", |__p| {
                            Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
                        }),
                    ],
                )
            };
        }
        let mut in_ : Insn = Insn { op : (  * std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 , arg : 0 , } ;
        {
            let mut a: Vec<libc::c_char> = vec![0];
            let _dtor_a = DestroyGuard::new(&raw mut a);
            if std_basic_ios_char__std_char_traits_char__::to_bool(LvalueRef::bind(
                &raw const (*(*(({
                    let _in_: *mut std_basic_istream_char__std_char_traits_char__ = &mut ls.__base;
                    operator_shr_150(LvalueRef::bind(_in_), LvalueRef::bind(&mut a))
                })
                .as_ptr()
                    as *mut std_basic_istream_char__std_char_traits_char__))
                    .__vbase_ptr),
            )) {
                let mut used: usize = 0_usize;
                match ::libcc2rs::catch::<()>(&["St16invalid_argument"], || unsafe {
                    in_.arg = stoi_184(LvalueRef::bind(&a), &mut used as *mut usize, 0);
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
        CxxVector::push_back((&mut p).bind_lvalue(), in_);
    }
    {
        let mut __begin1: RandomAccessIterator<(u64, Vec<libc::c_char>)> = (fix).begin();
        let mut __end1: RandomAccessIterator<(u64, Vec<libc::c_char>)> = (fix).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_185: *mut (u64, Vec<libc::c_char>) =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut (u64, Vec<libc::c_char>)));
            let i: *mut u64 = &mut *(*__decomp_185).get_mut::<0>();
            let l: *mut Vec<libc::c_char> = &mut *(*__decomp_185).get_mut::<1>();
            (*(p ).element(   ( * i ) as usize    )) . arg =   * ((std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::at_6 ( LvalueRef::bind(&raw mut labels ) , LvalueRef ::bind ( & ( * l ) ) , ) ).as_ptr() as *mut i32 )   ;
        }
    }
    Constructor::construct(__return, ((&mut p).bind_rvalue(),));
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
        let _a0 = _a0.as_ptr() as *const Registry;
        std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____::constructor_3(&raw mut (*this).f_, LvalueRef::bind(& ( * _a0 ) . f_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).f_));
            }
        });
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Registry>) {
        let _a0 = _a0.as_ptr() as *mut Registry;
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
        let this = this.as_ptr() as *mut Registry;
        {
            temporary!(__tmp_127: std_type_index = ZeroInitialization::zero_init());
            temporary!(__tmp_128: FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_128 = lambda!(
                        {
                            let f: FnPtr<fn(*mut Vec<libc::c_char>, i32)> = f.copy_from();
                        },
                        |__return: *mut Vec<libc::c_char>, mut p: *const ::libc::c_void| {
                            f.call(__return, *(p as *const i32));
                            return;
                        }
                    )
                );
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0 ( LvalueRef::bind(&raw mut ( * ((  { let __object = &raw mut ( * this ) . f_ ; temporary!(__tmp_127, std_type_index::constructor_1(&raw mut __tmp_127, LvalueRef::bind( (type_info_of_155 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_127 ) , ) }   ).as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ) ) ) , RvalueRef ::bind ( & mut __tmp_128 ) , )
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_(
        this: LvalueRef<Self>,
        mut f: FnPtr<fn(*mut Vec<libc::c_char>, LvalueRef<Const<Vec<libc::c_char>>>)>,
    ) -> LvalueRef<Registry> {
        let this = this.as_ptr() as *mut Registry;
        {
            temporary!(__tmp_129: std_type_index = ZeroInitialization::zero_init());
            temporary!(__tmp_130: FnPtr<fn(*mut Vec<libc::c_char> ,*const ::libc::c_void ,)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_130 = lambda!(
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
                std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_assign_10_class__lambda_at_program_virtual_machine_cpp_160_21__0_2 ( LvalueRef::bind(&raw mut ( * ((  { let __object = &raw mut ( * this ) . f_ ; temporary!(__tmp_129, std_type_index::constructor_1(&raw mut __tmp_129, LvalueRef::bind( (type_info_of_155 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____ :: operator_index_5 ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_129 ) , ) }   ).as_ptr() as *mut std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ ) ) ) , RvalueRef ::bind ( & mut __tmp_130 ) , )
            }
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn show_2_int(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<i32>>,
    ) {
        let this = this.as_ptr() as *const Registry;
        let t = t.as_ptr() as *const i32;
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_131: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw const ( * this ) . f_ . __base ; temporary!(__tmp_131, std_type_index::constructor_1(&raw mut __tmp_131, LvalueRef::bind( (type_info_of_155 ( c"i" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_131 ) , ) }   } ;
        if {
            temporary!(__tmp_132: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_132 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_173(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_132))
            }
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    c"?".as_ptr(),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (  * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , __return ,   ( t ) as *const ::libc::c_void   , ) ;
        };
        return;
    }
    pub unsafe fn show_2_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *const Registry;
        let t = t.as_ptr() as *const Vec<libc::c_char>;
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_133: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw const ( * this ) . f_ . __base ; temporary!(__tmp_133, std_type_index::constructor_1(&raw mut __tmp_133, LvalueRef::bind( (type_info_of_155 ( c"NSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEE" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_133 ) , ) }   } ;
        if {
            temporary!(__tmp_134: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_134 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_173(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_134))
            }
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    c"?".as_ptr(),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (  * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , __return ,   ( t ) as *const ::libc::c_void   , ) ;
        };
        return;
    }
    pub unsafe fn show_2_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        t: LvalueRef<Const<f64>>,
    ) {
        let this = this.as_ptr() as *const Registry;
        let t = t.as_ptr() as *const f64;
        let mut it : std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = { temporary!(__tmp_135: std_type_index = ZeroInitialization::zero_init());  { let __object = &raw const ( * this ) . f_ . __base ; temporary!(__tmp_135, std_type_index::constructor_1(&raw mut __tmp_135, LvalueRef::bind( (type_info_of_155 ( c"d" .as_ptr() , ) ).as_ptr() as *const std_type_info   )) ); std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::find_57 ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_135 ) , ) }   } ;
        if {
            temporary!(__tmp_136: std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ = ZeroInitialization::zero_init());
            {
                let _a: *const std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_  = & it ;
                temporary!(__tmp_136 = std___cpp2rust_tree_std_type_index__std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std___cpp2rust_key_of_map_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____std_less_std_type_index___std_allocator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr______true_::end_22 ( LvalueRef::bind(&raw const ( * this ) . f_ . __base ) , ) );
                operator_eq_173(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_136))
            }
        } {
            (__return).write(
                std::slice::from_raw_parts(
                    c"?".as_ptr(),
                    (0..).take_while(|&i| *(c"?".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec(),
            );
        } else {
            std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ :: operator_call ( LvalueRef::bind(&raw const (  * std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____true_ :: operator_arrow ( LvalueRef::bind(&raw const it ) , )   ).1 ) , __return ,   ( t ) as *const ::libc::c_void   , ) ;
        };
        return;
    }
}
pub unsafe fn crc_186(s: LvalueRef<Const<Vec<libc::c_char>>>) -> u32 {
    let s = s.as_ptr() as *const Vec<libc::c_char>;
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
            let mut ch: u8 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *const libc::c_char)) as u8;
            c = ((*std::cell::LazyCell::force_mut(&mut *&raw mut t_187))
                [(((c) ^ (ch as u32)) & (255_u32)) as usize])
                ^ ((c) >> (8));
        }
    }
    return !c;
}
static mut t_187: std::cell::LazyCell<[u32; 256]> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: [u32; 256] = ZeroInitialization::zero_init();
        FnPtr::<fn(*mut [u32; 256])>::new(|__return: *mut [u32; 256]| unsafe {
            let mut a: [u32; 256] = std::array::from_fn::<_, 256, _>(|_| 0_u32);
            {
                let mut i: u32 = 0_u32;
                'loop_: while (i) < (256_u32) {
                    'for_body: {
                        let mut c: u32 = i;
                        {
                            let mut k: i32 = 0;
                            'loop_: while (k) < (8) {
                                'for_body: {
                                    c = if ((c) & (1_u32)) != 0 {
                                        (3988292384_u32) ^ ((c) >> (1))
                                    } else {
                                        (c) >> (1)
                                    };
                                }
                                k.prefix_inc();
                            }
                        }
                        a[i as usize] = c;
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
    object!(
        src,
        std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
        |src| {
            temporary!(__tmp_137: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(src, LvalueRef::bind(temporary!(__tmp_137 = std::slice::from_raw_parts( c"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" .as_ptr()  , (0..).take_while(|&i| *(c"\n  push 5\n  store 0        ; n\n  push 1\n  store 1\nloop: \n  load 0\n  jz done\n  load 1\n  load 0\n  mul\n  store 1\n  load 0\n  push 0x1\n  sub\n  store 0\n  jmp loop\ndone:\n  load 1\n  print\n  call f\n  halt\nf:\n  push 7\n  print\n  ret\n" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ),  8 as std__Ios_Openmode   )
        }
    );
    object!(p, CxxVector<Insn>, |p| assemble_182(
        p,
        LvalueRef::bind(&mut src.__base),
    ));
    object!(
        out,
        std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::constructor_1()
    );
    object!(vm, Vm::constructor_1(LvalueRef::bind(&mut out.__base)));
    Vm::exec(LvalueRef::bind(&raw mut vm), LvalueRef::bind(&p));
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_138: Vec<libc::c_char> = ZeroInitialization::zero_init());
            & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_12 ( LvalueRef::bind(&raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_165)) ) ,   ( (p ).size() ) as u64   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_145 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; temporary!(__tmp_138, std_basic_ostringstream_char__std_char_traits_char___std_allocator_char__::str_18 ( LvalueRef::bind(&raw const out ) , &raw mut __tmp_138 , ) ); operator_shl_148 ( LvalueRef ::bind ( _out ) , LvalueRef ::bind ( & mut __tmp_138 ) , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
        };
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _os: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain0;
                    operator_shl_177(LvalueRef::bind(_os), (*(p).element(0_usize)).op)
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                let _o: Op = (*(p).back()).op;
                operator_shl_177(LvalueRef::bind(_os), _o)
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_145(LvalueRef::bind(_out), '\n' as libc::c_char)
        };
    }
    match ::libcc2rs::catch::<()>(&["7VmError"], || unsafe {
        {
            temporary!(__tmp_139: CxxVector<Insn> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_139,
                    Constructor::construct(
                        &raw mut __tmp_139,
                        ((&mut (CxxInitializerList::new(
                            &mut ([Insn { op: Op_Add, arg: 0 },]) as *const Insn,
                            1
                        )))
                            .bind_parameter_object(),)
                    )
                );
                Vm::exec(
                    LvalueRef::bind(&raw mut vm),
                    LvalueRef::bind(&mut __tmp_139),
                )
            }
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut VmError>("7VmError") {
                let e: *const VmError = __thrown;
                {
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let __object = &raw mut (*(({
                            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                                &mut (*(({
                                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                                        &mut (*&mut **std::cell::LazyCell::force_mut(
                                            &mut *&raw mut cout_165,
                                        ));
                                    operator_shl_146(
                                        LvalueRef::bind(_out),
                                        std_runtime_error::what_virtual(LvalueRef::bind(
                                            &raw const (*e).__base,
                                        )),
                                    )
                                })
                                .as_ptr()
                                    as *mut std_basic_ostream_char__std_char_traits_char__));
                            operator_shl_145(LvalueRef::bind(_out), ' ' as libc::c_char)
                        })
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                        let _value: u64 = VmError::pc(LvalueRef::bind(&raw const (*e))) as u64;
                        std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                            LvalueRef::bind(__object),
                            _value,
                        )
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_145(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["St9exception"], || unsafe {
        object!(
            bad,
            std_basic_istringstream_char__std_char_traits_char___std_allocator_char__,
            |bad| {
                temporary!(__tmp_140: Vec<libc::c_char> = ZeroInitialization::zero_init());
                std_basic_istringstream_char__std_char_traits_char___std_allocator_char__::constructor_3(bad, LvalueRef::bind(temporary!(__tmp_140 = std::slice::from_raw_parts( c"push 1\nfoo" .as_ptr()  , (0..).take_while(|&i| *(c"push 1\nfoo" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) ),  8 as std__Ios_Openmode   )
            }
        );
        {
            temporary!(__tmp_141: CxxVector<Insn> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_141,
                    assemble_182(&raw mut __tmp_141, LvalueRef::bind(&mut bad.__base),)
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
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_165));
                        operator_shl_146(
                            LvalueRef::bind(_out),
                            std_exception::what_virtual(LvalueRef::bind(&raw const (*e))),
                        )
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    operator_shl_145(LvalueRef::bind(_out), '\n' as libc::c_char)
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(r, Registry::constructor_1());
    Registry::reg_1_class_std_basic_string_char__class__lambda_at_program_virtual_machine_cpp_233_24_ ( LvalueRef::bind(&raw mut ( * ((Registry::reg_1_int_class__lambda_at_program_virtual_machine_cpp_231_14_ ( LvalueRef::bind(&raw mut r ) , FnPtr::<fn(*mut Vec<libc::c_char> ,i32 ,)>::new ( | __return: *mut Vec<libc::c_char> , mut i : i32 , | { unsafe { __return .write ( { temporary!(__tmp_142: Vec<libc::c_char> = ZeroInitialization::zero_init());{let mut __s = ::std::slice::from_raw_parts( c"int " .as_ptr()  , libc::strlen( c"int " .as_ptr()  )).to_vec(); __s.extend_from_slice( &(*temporary!(__tmp_142 = i32::format_into( i  , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ) )  ); __s} } ) ;
return ;
;
} } ) , ) ).as_ptr() as *mut Registry ) ) ) , FnPtr::<fn(*mut Vec<libc::c_char> ,LvalueRef<Const<Vec<libc::c_char> >>,)>::new ( | __return: *mut Vec<libc::c_char> , s: LvalueRef<Const<Vec<libc::c_char> >>, | { unsafe { let s =  s.as_ptr() as *const Vec<libc::c_char>  ; __return .write ( {let mut __s =  {let mut __s = vec![   '\"' as libc::c_char    ]; __s.extend_from_slice( &( * s )  ); __s}  ; __s.append_chars(&[   '\"' as libc::c_char    ]); __s} ) ;
return ;
;
} } ) , ) ;
    {
        temporary!(__tmp_144: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_146: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_145: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_148: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                            &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_165));
                        temporary!(__tmp_143, {
                            temporary!(__tmp_144 = 4);
                            Registry::show_2_int(
                                LvalueRef::bind(&raw const r),
                                &raw mut __tmp_143,
                                LvalueRef::bind(&mut __tmp_144),
                            )
                        });
                        operator_shl_148(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_143))
                    })
                    .as_ptr()
                        as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(__tmp_145, {
                        temporary!(
                            __tmp_146 = std::slice::from_raw_parts(
                                c"s".as_ptr(),
                                (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        Registry::show_2_class_std_basic_string_char_(
                            LvalueRef::bind(&raw const r),
                            &raw mut __tmp_145,
                            LvalueRef::bind(&mut __tmp_146),
                        )
                    });
                    operator_shl_148(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_145))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                temporary!(__tmp_147, {
                    temporary!(__tmp_148 = 2_f64);
                    Registry::show_2_double(
                        LvalueRef::bind(&raw const r),
                        &raw mut __tmp_147,
                        LvalueRef::bind(&mut __tmp_148),
                    )
                });
                operator_shl_148(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_147))
            })
            .as_ptr()
                as *mut std_basic_ostream_char__std_char_traits_char__));
            operator_shl_145(LvalueRef::bind(_out), '\n' as libc::c_char)
        }
    };
    {
        let __chain0: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_149: std___cpp2rust_set_width = ZeroInitialization::zero_init());
            temporary!(__tmp_150: std___cpp2rust_set_fill_char_ = ZeroInitialization::zero_init());
            &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _stream: *mut std_basic_ostream_char__std_char_traits_char__ =
                        &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_5(
                            LvalueRef::bind(
                                &raw mut (*&mut **std::cell::LazyCell::force_mut(
                                    &mut *&raw mut cout_165,
                                )),
                            ),
                            Some(
                                hex_114
                                    as unsafe fn(
                                        LvalueRef<std_ios_base>,
                                    )
                                        -> LvalueRef<std_ios_base>,
                            ),
                        ))
                        .as_ptr()
                            as *mut std_basic_ostream_char__std_char_traits_char__));
                    temporary!(__tmp_149 = setw_160(8,));
                    operator_shl_159(LvalueRef::bind(_stream), LvalueRef::bind(&mut __tmp_149))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                temporary!(__tmp_150 = setfill_162('0' as libc::c_char,));
                operator_shl_161(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_150))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        };
        let __chain1: *mut std_basic_ostream_char__std_char_traits_char__ = {
            temporary!(__tmp_151: Vec<libc::c_char> = ZeroInitialization::zero_init());
            & mut ( * ((  { let _out: *mut std_basic_ostream_char__std_char_traits_char__  = & mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_5 ( LvalueRef::bind(&raw mut ( * ((std_basic_ostream_char__std_char_traits_char__ :: operator_shl_10 ( LvalueRef::bind(&raw mut ( * __chain0 ) ) ,   { temporary!(__tmp_151 = std::slice::from_raw_parts( c"123456789" .as_ptr()  , (0..).take_while(|&i| *(c"123456789" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ); crc_186 ( LvalueRef ::bind ( & mut __tmp_151 ) , ) }   , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ) , Some(dec_113 as unsafe fn(LvalueRef<std_ios_base >,) -> LvalueRef<std_ios_base >) , ) ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) ) ; operator_shl_145 ( LvalueRef ::bind ( _out ) ,   ' ' as libc::c_char   , ) }   ).as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__ ) )
        };
        {
            temporary!(__tmp_152: std_bitset_8_ = ZeroInitialization::zero_init());
            {
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
                    let _os: *mut std_basic_ostream_char__std_char_traits_char__ = __chain1;
                    temporary!(
                        __tmp_152,
                        std_bitset_8_::constructor_2(&raw mut __tmp_152, 165_u64)
                    );
                    operator_shl_153(LvalueRef::bind(_os), LvalueRef::bind(&mut __tmp_152))
                })
                .as_ptr()
                    as *mut std_basic_ostream_char__std_char_traits_char__));
                operator_shl_145(LvalueRef::bind(_out), '\n' as libc::c_char)
            }
        };
    }
    0
}
pub unsafe fn array_at_180(self_: LvalueRef<[i64; 8]>, mut n: usize) -> LvalueRef<i64> {
    let self_ = self_.as_ptr() as *mut [i64; 8];
    if (n) >= (8_u64 as usize) {
        throwing___throw_out_of_range_176(c"array::at".as_ptr());
    }
    return LvalueRef::bind(&mut (&mut (*self_))[n]);
}
pub unsafe fn type_info_of_155(mut name: *const libc::c_char) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        throwing___throw_bad_typeid_190();
    }
    {
        let mut node: *mut Node_188 = *std::cell::LazyCell::force_mut(&mut *&raw mut first_189);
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
    (*std::cell::LazyCell::force_mut(&mut *&raw mut first_189)) = {
        let __p: *mut Node_188 = Box::leak(Box::new(<Node_188>::zero_init()));
        {
            std_type_info::constructor_1(&raw mut (*__p).info, name);
            (&raw mut (*__p).next).write(*std::cell::LazyCell::force_mut(&mut *&raw mut first_189));
        };
        __p
    };
    return LvalueRef::bind(&(*(*std::cell::LazyCell::force_mut(&mut *&raw mut first_189))).info);
}
pub unsafe fn throwing___throw_invalid_argument_191(mut what: *const libc::c_char) {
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
                Box::new(base_ptr!(__p, __base) as *mut std_logic_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
pub unsafe fn throwing___throw_length_error_192(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_out_of_range_176(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_193() {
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
pub unsafe fn throwing___throw_bad_typeid_190() {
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
pub unsafe fn throwing___throw_bad_function_call_154() {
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
pub unsafe fn basic_string_construct_141(
    __return: *mut Vec<libc::c_char>,
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while !({
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = & first ;
        operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                let mut __tmp_153 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_153);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}pub unsafe fn basic_string_rbegin_139 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_154: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_154 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}pub unsafe fn basic_string_rend_140 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_155: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_155 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_insert_143(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_157: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_157 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_156,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_156).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_158: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_158 = vec![c; (1_usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>()
            );
            throwing_basic_string_insert_194(
                LvalueRef::bind(self_),
                pos,
                LvalueRef::bind(&mut __tmp_158),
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
pub unsafe fn stoi_184(
    string: LvalueRef<Const<Vec<libc::c_char>>>,
    mut end: *mut usize,
    mut base: i32,
) -> i32 {
    let string = string.as_ptr() as *const Vec<libc::c_char>;
    let mut begin: *const libc::c_char = (*string).as_ptr();
    let mut after: *mut libc::c_char = std::ptr::null_mut();
    let mut saved: i32 = *libcc2rs::cpp2rust_errno_unsafe();
    (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
    let mut value: i64 = libc::strtol(begin, &mut after as *mut *mut libc::c_char, base);
    if ((after).cast_const()) == (begin) {
        throwing___throw_invalid_argument_191(c"stoi".as_ptr());
    }
    if ((*libcc2rs::cpp2rust_errno_unsafe()) == (libc::ERANGE))
        || ((value) != ((value as i32) as i64))
    {
        throwing___throw_out_of_range_176(c"stoi".as_ptr());
    }
    (*libcc2rs::cpp2rust_errno_unsafe()) = saved;
    if !((end).is_null()) {
        (*end) = (((after as usize).wrapping_sub(begin as usize).cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
            as usize;
    }
    return value as i32;
}
pub unsafe fn basic_string_get_allocator_156(
    __return: *mut CxxAllocator<libc::c_char>,
    _a0: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *const Vec<libc::c_char>;
    __return.write(CxxAllocator::zero_init());
    return;
}
pub unsafe fn char_traits_eq_149(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_length_147(mut chars: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while ((*chars.offset((n) as isize)) as i32) != ((0 as libc::c_char) as i32) {
        n.prefix_inc();
    }
    return n;
}
pub unsafe fn char_traits_copy_118(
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
pub unsafe fn char_traits_eof_115() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_to_int_type_117(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_119(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_eq_int_type_116(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_157(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
}
pub unsafe fn check_position_195(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut name: *const libc::c_char,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*self_).len() - 1) {
        {
            temporary!(__tmp_160: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_161: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_159: Vec<libc::c_char> = ZeroInitialization::zero_init());
            throwing___throw_out_of_range_176(
                (*temporary!(
                    __tmp_159 = {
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
                                            __tmp_160 = u64::format_into(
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
                                    __tmp_161 = u64::format_into(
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
pub unsafe fn throwing_basic_string_substr_49(
    __return: *mut Vec<libc::c_char>,
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    check_position_195(LvalueRef::bind(self_), pos, c"substr".as_ptr());
    __return.write({
        let __range = (pos)..::std::cmp::min((pos).saturating_add(n), (*self_).len() - 1);
        let mut __tmp1 = (&(*self_))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    });
    return;
}
pub unsafe fn throwing_basic_string_erase_183(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    check_position_195(LvalueRef::bind(self_), pos, c"erase".as_ptr());
    return LvalueRef::bind({
        (*self_).replace_chars(pos, n, &[]);
        &raw mut (*self_)
    });
}
pub unsafe fn throwing_basic_string_insert_194(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    check_position_195(LvalueRef::bind(self_), pos, c"insert".as_ptr());
    return LvalueRef::bind({
        (*self_).insert_chars(pos, (*other).chars());
        &raw mut (*self_)
    });
}
pub unsafe fn check_memory_of_vector_196(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64)
            .wrapping_div(::std::mem::size_of::<std___cpp2rust_locale_facet>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_193();
    }
}
pub unsafe fn check_memory_of_vector_197(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_193();
    }
}
pub unsafe fn throwing_vector_construct_144(
    __return: *mut CxxVector<libc::c_char>,
    mut n: usize,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        > ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_192(
            c"cannot create std::vector larger than max_size()".as_ptr(),
        );
    }
    check_memory_of_vector_197(n);
    Constructor::construct(__return, (n,));
    return;
}
pub unsafe fn throwing_vector_resize_45(
    self_: LvalueRef<CxxVector<std___cpp2rust_locale_facet>>,
    mut n: usize,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<std___cpp2rust_locale_facet>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_192(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_196(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_vector_resize_158(self_: LvalueRef<CxxVector<libc::c_char>>, mut n: usize) {
    let self_ = self_.as_ptr() as *mut CxxVector<libc::c_char>;
    if (n) > ((*self_).max_size()) {
        throwing___throw_length_error_192(c"vector::_M_default_append".as_ptr());
    }
    check_memory_of_vector_197(n);
    CxxVector::resize((self_).bind_lvalue(), n);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Node_188 {
    pub info: std_type_info,
    pub next: *mut Node_188,
}
static mut first_189: std::cell::LazyCell<*mut Node_188> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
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
        let a = a.as_ptr() as *mut CxxAllocator<(u64, Vec<libc::c_char>)>;
        let args_2 = args_2.as_ptr() as *mut u64;
        let args_3 = args_3.as_ptr() as *mut Vec<libc::c_char>;
        &({
            let __p: *mut (u64, Vec<libc::c_char>) = (p as *mut ::libc::c_void).cast();
            (__p).write((*args_2, (*args_3).clone()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_locale {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_locale::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, Op) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, Op) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, Op) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i32) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i32) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i32) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type IndirectionResult = LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (std_type_index, std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_3(__return, LvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Const<Self>>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::constructor_4(__return, RvalueRef::bind(args )) ;
} }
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
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_type_index {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Insn {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____Op___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_type_index__std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr_____false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Insn {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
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
impl CopyAssignable for std_bitset_8__reference {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_bitset_8__reference::copy_assign is never defined")
    }
}
impl CopyAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::copy_assign is never defined") } }
impl MoveAssignable for std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_function_std_basic_string_char__std_char_traits_char___std_allocator_char____const_void_ptr__::move_assign is never defined") } }
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const none_34);
    std::cell::LazyCell::force(&*&raw const ctype_35);
    std::cell::LazyCell::force(&*&raw const numeric_36);
    std::cell::LazyCell::force(&*&raw const collate_37);
    std::cell::LazyCell::force(&*&raw const time_38);
    std::cell::LazyCell::force(&*&raw const monetary_39);
    std::cell::LazyCell::force(&*&raw const messages_40);
    std::cell::LazyCell::force(&*&raw const all_41);
    std::cell::LazyCell::force(&*&raw const boolalpha_79);
    std::cell::LazyCell::force(&*&raw const dec_80);
    std::cell::LazyCell::force(&*&raw const fixed_81);
    std::cell::LazyCell::force(&*&raw const hex_82);
    std::cell::LazyCell::force(&*&raw const internal_83);
    std::cell::LazyCell::force(&*&raw const left_84);
    std::cell::LazyCell::force(&*&raw const oct_85);
    std::cell::LazyCell::force(&*&raw const right_86);
    std::cell::LazyCell::force(&*&raw const scientific_87);
    std::cell::LazyCell::force(&*&raw const showbase_88);
    std::cell::LazyCell::force(&*&raw const showpoint_89);
    std::cell::LazyCell::force(&*&raw const showpos_90);
    std::cell::LazyCell::force(&*&raw const skipws_91);
    std::cell::LazyCell::force(&*&raw const unitbuf_92);
    std::cell::LazyCell::force(&*&raw const uppercase_93);
    std::cell::LazyCell::force(&*&raw const adjustfield_94);
    std::cell::LazyCell::force(&*&raw const basefield_95);
    std::cell::LazyCell::force(&*&raw const floatfield_96);
    std::cell::LazyCell::force(&*&raw const badbit_97);
    std::cell::LazyCell::force(&*&raw const eofbit_98);
    std::cell::LazyCell::force(&*&raw const failbit_99);
    std::cell::LazyCell::force(&*&raw const goodbit_100);
    std::cell::LazyCell::force(&*&raw const app_101);
    std::cell::LazyCell::force(&*&raw const ate_102);
    std::cell::LazyCell::force(&*&raw const binary_103);
    std::cell::LazyCell::force(&*&raw const in_104);
    std::cell::LazyCell::force(&*&raw const out_105);
    std::cell::LazyCell::force(&*&raw const trunc_106);
    std::cell::LazyCell::force(&*&raw const __noreplace_107);
    std::cell::LazyCell::force(&*&raw const beg_108);
    std::cell::LazyCell::force(&*&raw const cur_109);
    std::cell::LazyCell::force(&*&raw const end_110);
    std::cell::LazyCell::force(&*&raw const upper_120);
    std::cell::LazyCell::force(&*&raw const lower_121);
    std::cell::LazyCell::force(&*&raw const alpha_122);
    std::cell::LazyCell::force(&*&raw const digit_123);
    std::cell::LazyCell::force(&*&raw const xdigit_124);
    std::cell::LazyCell::force(&*&raw const space_125);
    std::cell::LazyCell::force(&*&raw const print_126);
    std::cell::LazyCell::force(&*&raw const graph_127);
    std::cell::LazyCell::force(&*&raw const cntrl_128);
    std::cell::LazyCell::force(&*&raw const punct_129);
    std::cell::LazyCell::force(&*&raw const alnum_130);
    std::cell::LazyCell::force(&*&raw const blank_131);
    std::cell::LazyCell::force(&*&raw const table_size_132);
    std::cell::LazyCell::force(&*&raw const id_53);
    std::cell::LazyCell::force(&*&raw const id_57);
    std::cell::LazyCell::force(&*&raw const id_55);
    std::cell::LazyCell::force(&*&raw const kWords_152);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_163);
    std::cell::LazyCell::force(&*&raw const cout_165);
    std::cell::LazyCell::force(&*&raw const table__179);
}
