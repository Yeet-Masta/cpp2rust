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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = container.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).container_).write(container);
    }    pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<libc::c_char >>, ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let mut __tmp_0 = { (*this).container_ };
            let mut __tmp_1 = { *value };
            (*__tmp_0).pop();
            (*__tmp_0).push(__tmp_1);
            (*__tmp_0).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ >{
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this =  this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        return *this;
    }
}
impl IteratorTraits
    for std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let container = container.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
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
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: EmptyObject,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec((*t_).as_mut_ptr()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [libc::c_char; 16],
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((0) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<libc::c_char>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::begin(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: EmptyObject,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                __return.write(RandomAccessIterator::Vec(
                    (*t_).as_mut_ptr().add((*t_).len() - 1),
                ));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [libc::c_char; 16],
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        {
            const _: () = assert!(true, "is_lvalue_reference_v<_Tp>");;
            return (*t_).as_mut_ptr().offset((16 as usize) as isize);
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::end(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<libc::c_char>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::end(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: EmptyObject,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                return (*t_).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [libc::c_char; 16],
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        {
            return 16 as usize;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut CxxVector<libc::c_char>;
        {
            {
                return (*t_).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *const std_span_char__18446744073709551615_;
        {
            {
                return std_span_char__18446744073709551615_::size(LvalueRef::bind(
                    &raw const (*t_),
                ));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: EmptyObject,
}
impl std_ranges___access__Data {
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_char__ref_arr16arr() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_span_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_span_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        {
            return (*t_).as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_char__ref_arr16arr(
        this: LvalueRef<Const<Self>>,
        t_: *mut [libc::c_char; 16],
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        {
            return {
                temporary!(__tmp_8: std_ranges___access__Begin = ZeroInitialization::zero_init());
                to_address_3(
                    std_ranges___access__Begin::operator_call_2_char__ref_arr16arr(
                        LvalueRef::bind(
                            &(*(temporary!(__tmp_8 = <std_ranges___access__Begin>::default()))),
                        ),
                        t_,
                    ),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_span_char__18446744073709551615_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut std_span_char__18446744073709551615_;
        {
            return std_span_char__18446744073709551615_::data(LvalueRef::bind(&raw const (*t_)));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *mut CxxVector<libc::c_char>;
        {
            return (*t_).data();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_span_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_span_char__18446744073709551615_>>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Data;
        let t_ = t_.as_ptr() as *const std_span_char__18446744073709551615_;
        {
            return std_span_char__18446744073709551615_::data(LvalueRef::bind(&raw const (*t_)));
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut size_4: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut data_5: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null()
        } else {
            &(*first) as *const libc::c_char
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
    }
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_6_2(
        this: *mut Self,
        range: RvalueRef<std_span_char__18446744073709551615_>,
    ) {
        let range = range.as_ptr() as *mut std_span_char__18446744073709551615_;
        (&raw mut (*this).data_).write(
            (std_ranges___access__Data::operator_call_2_class_std_span_char__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut data_5)),
                ),
                LvalueRef::bind(range),
            ))
            .cast_const(),
        );
        (&raw mut (*this).size_).write(
            std_ranges___access__Size::operator_call_2_class_std_span_char__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_4)),
                ),
                LvalueRef::bind(range),
            ),
        );
    }
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_6_3(this: *mut Self, range: LvalueRef<CxxVector<libc::c_char>>) {
        let range = range.as_ptr() as *mut CxxVector<libc::c_char>;
        (&raw mut (*this).data_).write(
            (std_ranges___access__Data::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut data_5)),
                ),
                LvalueRef::bind(range),
            ))
            .cast_const(),
        );
        (&raw mut (*this).size_).write(
            std_ranges___access__Size::operator_call_2_class_std_vector_char__ref(
                LvalueRef::bind(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_4)),
                ),
                LvalueRef::bind(range),
            ),
        );
    }
}
pub static mut npos_6: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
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
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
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
            std::process::abort();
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
    pub unsafe fn compare_31(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) && ((i) < (other.size_)) {
                'for_body: {
                    if {
                        let _a: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        char_traits_lt_7(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const libc::c_char = &(*other.data_.offset((i) as isize));
                        let _b: *const libc::c_char = &(*(*this).data_.offset((i) as isize));
                        char_traits_lt_7(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    pub unsafe fn find_47(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        'loop_: while (pos) < ((*this).size_) {
            'for_body: {
                if char_traits_eq_8(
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
            temporary!(__tmp_9: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_9 = 0 as libc::c_char);
                char_traits_eq_8(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_9),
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
pub unsafe fn operator_eq_9(
    mut a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    return ((std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const a,
    ))) == (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
        &raw const b,
    )))) && ((std_basic_string_view_char__std_char_traits_char__::compare_31(
        LvalueRef::bind(&raw const a),
        b,
    )) == (0));
}
pub unsafe fn operator_shl_10(
    out: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<std_basic_ostream_char__std_char_traits_char__> {
    let out = out.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    {
        return LvalueRef::bind({
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &mut (*(({
                let _out: *mut std_basic_ostream_char__std_char_traits_char__ = out;
                temporary!(
                    __tmp_10 = std::slice::from_raw_parts(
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
                operator_shl_11(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_10))
            })
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__))
        });
    }
    panic!("ub: non-void function does not return a value")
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
            temporary!(__tmp_11: std_locale = ZeroInitialization::zero_init());
            std_locale::constructor_7(
                this,
                LvalueRef::bind(other),
                LvalueRef::bind(temporary!(
                    __tmp_11,
                    std_locale::constructor_3(&raw mut __tmp_11, name)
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
            && ({
                let mut __tmp_12 = { (libc::setlocale(category, std::ptr::null())).cast_const() };
                (*name) == {
                    std::slice::from_raw_parts(
                        __tmp_12,
                        (0..).take_while(|&i| *(__tmp_12).add(i) != 0).count() + 1,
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
                            (__tmp_13, __tmp_14) => {
                                (*__tmp_14) = (*__tmp_13).clone();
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
                        let mut __tmp_15 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut kinds_26))[(i) as usize]
                        };
                        let __s =
                            ::std::slice::from_raw_parts(__tmp_15, libc::strlen(__tmp_15)).to_vec();
                        (result).append_chars(&__s);
                    };
                    {
                        (result).append_chars(&['=' as libc::c_char]);
                    };
                    {
                        (result).append_chars(
                            (*((*this).names).element(if (i) < (6) {
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut order_27))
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
                temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_16 = std::slice::from_raw_parts(
                            c"C".as_ptr(),
                            (0..).take_while(|&i| *(c"C".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        other,
                        c"LANG".as_ptr(),
                        LvalueRef::bind(&mut __tmp_16),
                    )
                }
            });
            object!(any, Vec<libc::c_char>, |any| {
                temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_17 = std::slice::from_raw_parts(
                            c"".as_ptr(),
                            (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    std___cpp2rust_locale_impl::environment(
                        any,
                        c"LC_ALL".as_ptr(),
                        LvalueRef::bind(&mut __tmp_17),
                    )
                }
            });
            {
                let mut i: i32 = 0;
                'loop_: while (i) < (7) {
                    'for_body: {
                        {
                            temporary!(__tmp_19: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            match (
                                temporary!(
                                    __tmp_19,
                                    if !((any).len() <= 1) {
                                        (&raw mut __tmp_19).write((any).clone());
                                    } else {
                                        if (i) < (6) {
                                            std___cpp2rust_locale_impl::environment(
                                                &raw mut __tmp_19,
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_28,
                                                ))
                                                    [(i) as usize],
                                                LvalueRef::bind(&other),
                                            );
                                        } else {
                                            (&raw mut __tmp_19).write((other).clone());
                                        };
                                    }
                                ) as *mut Vec<libc::c_char>,
                                &mut *((*impl_).names).element(i as usize)
                                    as *mut Vec<libc::c_char>,
                            ) {
                                (__tmp_18, __tmp_20) => {
                                    (*__tmp_20) = std::mem::replace(&mut (*__tmp_18), vec![0]);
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
                            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
                            (text).find_chars(
                                (*temporary!(
                                    __tmp_21 = {
                                        let mut __tmp2 = {
                                            let mut __tmp_22 = {
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut kinds_28,
                                                ))
                                                    [(i) as usize]
                                            };
                                            std::slice::from_raw_parts(
                                                __tmp_22,
                                                (0..)
                                                    .take_while(|&i| *(__tmp_22).add(i) != 0)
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
                                temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
                                match (
                                    temporary!(
                                        __tmp_24 = {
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
                                    (__tmp_23, __tmp_25) => {
                                        (*__tmp_25) = std::mem::replace(&mut (*__tmp_23), vec![0]);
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
                (__tmp_26, __tmp_27) => {
                    (*__tmp_27) = (*__tmp_26).clone();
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
                    temporary!(__tmp_28: std___cpp2rust_c_locale = ZeroInitialization::zero_init());
                    !(std___cpp2rust_c_locale::is_valid(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_28,
                            std___cpp2rust_c_locale::constructor_1(
                                &raw mut __tmp_28,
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
        std::cell::LazyCell::force(&*&raw const classic_29);
        return LvalueRef::bind(
            &(*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_29)),
        );
    }
}
pub unsafe fn __cpp2rust_global_locale_24() -> LvalueRef<std_locale> {
    std::cell::LazyCell::force(&*&raw const global_30);
    return LvalueRef::bind(
        &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_30)),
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
            temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
            !((*temporary!(
                __tmp_29,
                std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_29,)
            )) == {
                std::slice::from_raw_parts(
                    c"*".as_ptr(),
                    (0..).take_while(|&i| *(c"*".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        } {
            {
                temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
                libc::setlocale(
                    6,
                    (*temporary!(
                        __tmp_30,
                        std_locale::name(LvalueRef::bind(&raw const (*loc)), &raw mut __tmp_30,)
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
pub struct std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____
{
    __empty: EmptyObject,
}
impl std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____ { pub unsafe fn make ( _a0: LvalueRef<Const<std_locale >>, ) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ { let _a0 =  _a0.as_ptr() as *const std_locale  ; return ( { let __p: *mut std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___  = Box::leak(Box::new(<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ >::zero_init())); std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::constructor_1(__p, 0_usize ) ;
__p } ) .cast_const() ;
} }
pub unsafe fn __cpp2rust_find_facet_31(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_ctype_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_32))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_32))),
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
pub unsafe fn __cpp2rust_find_facet_33(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_numpunct_char_ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_34))),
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
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_34))),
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
pub unsafe fn __cpp2rust_find_facet_35(
    loc: LvalueRef<Const<std_locale>>,
) -> *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_locale_facet = std_locale::__find(
        LvalueRef::bind(&raw const (*loc)),
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_36))),
    );
    if (found).is_null() {
        found =  base_ptr!(std___cpp2rust_standard_facet_std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char____::make ( LvalueRef ::bind ( loc ) , ) , __base) as *const std_locale_facet   ;
        if (found).is_null() {
            return std::ptr::null();
        }
        found = std_locale::__add(
            LvalueRef::bind(&raw const (*loc)),
            LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut id_36))),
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
pub unsafe fn use_facet_37(loc: LvalueRef<Const<std_locale>>) -> LvalueRef<Const<std_ctype_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_ctype_char_ = __cpp2rust_find_facet_31(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_38(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_numpunct_char_>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_numpunct_char_ = __cpp2rust_find_facet_33(LvalueRef::bind(loc));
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
pub unsafe fn use_facet_39(
    loc: LvalueRef<Const<std_locale>>,
) -> LvalueRef<Const<std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___>> {
    let loc = loc.as_ptr() as *const std_locale;
    let mut found: *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ =
        __cpp2rust_find_facet_35(LvalueRef::bind(loc));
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
static mut kinds_26: std::cell::LazyCell<[*const libc::c_char; 12]> =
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
static mut order_27: std::cell::LazyCell<[i32; 6]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 3, 2, 4, 5] });
static mut kinds_28: std::cell::LazyCell<[*const libc::c_char; 6]> =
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
static mut classic_29: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: Box<std_locale> = {
            let mut __v: Box<std_locale> = Box::new(ZeroInitialization::zero_init());
            std_locale::constructor_3(&raw mut *__v, c"C".as_ptr());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut classic_29),
            ))
        });
        __static
    }
});
static mut global_30: std::cell::LazyCell<Box<std_locale>> = std::cell::LazyCell::new(|| unsafe {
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut global_30),
            ))
        });
        __static
    }
});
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
            LvalueRef::bind((generic_category_40()).as_ptr() as *const std_error_category),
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
                category_: ((generic_category_40()).as_ptr() as *const std_error_category),
            }
        }
    }
}
impl std_error_code {
    pub unsafe fn constructor_3_1(this: *mut Self, mut e: std_io_errc) {
        this.write({
            temporary!(__tmp_31: std_error_code = ZeroInitialization::zero_init());
            *(temporary!(__tmp_31 = make_error_code_41(e,)))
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
            LvalueRef::bind((system_category_42()).as_ptr() as *const std_error_category),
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
                category_: ((system_category_42()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn operator_eq_43(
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
            temporary!(__tmp_32: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_32 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_43(LvalueRef::bind(&mut __tmp_32), LvalueRef::bind(condition))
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
            let mut __tmp_33 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_33,
                (0..).take_while(|&i| *(__tmp_33).add(i) != 0).count() + 1,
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
            let mut __tmp_34 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_34,
                (0..).take_while(|&i| *(__tmp_34).add(i) != 0).count() + 1,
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
                    LvalueRef::bind((generic_category_40()).as_ptr() as *const std_error_category),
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
pub unsafe fn generic_category_40() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_44);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_44)).__base);
}
pub unsafe fn system_category_42() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_45);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_45)).__base);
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
            temporary!(__tmp_35: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_35,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_35,)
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
            temporary!(__tmp_37: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_36 = {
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
                                __tmp_37,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_37,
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
            temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_38 = std::slice::from_raw_parts(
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
            temporary!(__tmp_39: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_39 = std::slice::from_raw_parts(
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
static mut category_44: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_44),
                ))
            });
            __static
        }
    });
static mut category_45: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_45),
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
pub unsafe fn operator_bitand_46(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) & (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_47(
    mut a: std__Ios_Fmtflags,
    mut b: std__Ios_Fmtflags,
) -> std__Ios_Fmtflags {
    return ((a as i32) | (b as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitnot_48(mut a: std__Ios_Fmtflags) -> std__Ios_Fmtflags {
    return (!(a as i32)) as std__Ios_Fmtflags;
}
pub unsafe fn operator_bitor_assign_49(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitor_47(_a, b)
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
pub unsafe fn operator_bitand_assign_50(
    a: LvalueRef<std__Ios_Fmtflags>,
    mut b: std__Ios_Fmtflags,
) -> LvalueRef<Const<std__Ios_Fmtflags>> {
    let a = a.as_ptr() as *mut std__Ios_Fmtflags;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Fmtflags = *a;
                    operator_bitand_46(_a, b)
                }
            },
            a as *mut std__Ios_Fmtflags,
        ) {
            (__tmp_43, __tmp_42) => {
                __tmp_42.write(__tmp_43);
                __tmp_42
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
pub unsafe fn operator_bitand_51(
    mut a: std__Ios_Openmode,
    mut b: std__Ios_Openmode,
) -> std__Ios_Openmode {
    return ((a as i32) & (b as i32)) as std__Ios_Openmode;
}
pub unsafe fn operator_bitor_52(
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
pub unsafe fn operator_bitand_53(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) & (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_54(
    mut a: std__Ios_Iostate,
    mut b: std__Ios_Iostate,
) -> std__Ios_Iostate {
    return ((a as i32) | (b as i32)) as std__Ios_Iostate;
}
pub unsafe fn operator_bitor_assign_55(
    a: LvalueRef<std__Ios_Iostate>,
    mut b: std__Ios_Iostate,
) -> LvalueRef<Const<std__Ios_Iostate>> {
    let a = a.as_ptr() as *mut std__Ios_Iostate;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std__Ios_Iostate = *a;
                    operator_bitor_54(_a, b)
                }
            },
            a as *mut std__Ios_Iostate,
        ) {
            (__tmp_45, __tmp_44) => {
                __tmp_44.write(__tmp_45);
                __tmp_44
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
            let mut __tmp_46 = {
                if (code) == (std_io_errc_stream as i32) {
                    c"iostream error".as_ptr()
                } else {
                    c"Unknown error".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_46,
                (0..).take_while(|&i| *(__tmp_46).add(i) != 0).count() + 1,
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
pub unsafe fn iostream_category_56() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_57);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_57)).__base);
}
pub unsafe fn make_error_code_41(mut code: std_io_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            code as i32,
            LvalueRef::bind((iostream_category_56()).as_ptr() as *const std_error_category),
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
pub static mut boolalpha_58: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_boolalpha });
pub static mut dec_59: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_dec });
pub static mut fixed_60: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_fixed });
pub static mut hex_61: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_hex });
pub static mut internal_62: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_internal });
pub static mut left_63: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_left });
pub static mut oct_64: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_oct });
pub static mut right_65: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_right });
pub static mut scientific_66: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_scientific });
pub static mut showbase_67: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showbase });
pub static mut showpoint_68: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpoint });
pub static mut showpos_69: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_showpos });
pub static mut skipws_70: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_skipws });
pub static mut unitbuf_71: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_unitbuf });
pub static mut uppercase_72: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Fmtflags__S_uppercase });
pub static mut adjustfield_73: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_47(std__Ios_Fmtflags__S_left, std__Ios_Fmtflags__S_right);
            operator_bitor_47(_a, std__Ios_Fmtflags__S_internal)
        }
    });
pub static mut basefield_74: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let _a: std__Ios_Fmtflags =
                operator_bitor_47(std__Ios_Fmtflags__S_dec, std__Ios_Fmtflags__S_oct);
            operator_bitor_47(_a, std__Ios_Fmtflags__S_hex)
        }
    });
pub static mut floatfield_75: std::cell::LazyCell<std__Ios_Fmtflags> =
    std::cell::LazyCell::new(|| unsafe {
        operator_bitor_47(std__Ios_Fmtflags__S_scientific, std__Ios_Fmtflags__S_fixed)
    });
pub static mut badbit_76: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_badbit });
pub static mut eofbit_77: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_eofbit });
pub static mut failbit_78: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_failbit });
pub static mut goodbit_79: std::cell::LazyCell<std__Ios_Iostate> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Iostate__S_goodbit });
pub static mut app_80: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_app });
pub static mut ate_81: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_ate });
pub static mut binary_82: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_bin });
pub static mut in_83: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_in });
pub static mut out_84: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_out });
pub static mut trunc_85: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_trunc });
pub static mut noreplace_86: std::cell::LazyCell<std__Ios_Openmode> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Openmode__S_noreplace });
pub static mut beg_87: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_beg });
pub static mut cur_88: std::cell::LazyCell<std__Ios_Seekdir> =
    std::cell::LazyCell::new(|| unsafe { std__Ios_Seekdir__S_cur });
pub static mut end_89: std::cell::LazyCell<std__Ios_Seekdir> =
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
            operator_bitor_assign_49(LvalueRef::bind(_a), flags)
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
                operator_bitand_46(_a, {
                    let _a: std__Ios_Fmtflags = mask;
                    operator_bitnot_48(_a)
                })
            };
            let _b: std__Ios_Fmtflags = {
                let _a: std__Ios_Fmtflags = flags;
                operator_bitand_46(_a, mask)
            };
            operator_bitor_47(_a, _b)
        };
        return old;
    }
    pub unsafe fn unsetf(this: LvalueRef<Self>, mut mask: std__Ios_Fmtflags) {
        let this = this.as_ptr() as *mut std_ios_base;
        {
            let _a: *mut std__Ios_Fmtflags = &mut (*this).flags_;
            operator_bitand_assign_50(LvalueRef::bind(_a), {
                let _a: std__Ios_Fmtflags = mask;
                operator_bitnot_48(_a)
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
        let mut old: bool = *std::cell::LazyCell::force_mut(&mut *&raw mut synced_90);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut synced_90)) = sync;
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
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut next_91)).postfix_inc();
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
            operator_bitor_47(_a, 2 as std__Ios_Fmtflags)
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
                operator_bitor_assign_55(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
            };
            if ({
                let _a: std__Ios_Iostate = (*this).exceptions_;
                operator_bitand_53(_a, 1 as std__Ios_Iostate)
            }) != 0
            {
                {
                    temporary!(__tmp_47: std_error_code = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_ios_base_failure =
                                Box::leak(Box::new(<std_ios_base_failure>::zero_init()));
                            std_ios_base_failure::constructor_2(
                                __p,
                                c"ios_base::iword".as_ptr(),
                                LvalueRef::bind(temporary!(
                                    __tmp_47,
                                    std_error_code::constructor_3_1(
                                        &raw mut __tmp_47,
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
static mut category_57: std::cell::LazyCell<std___cpp2rust_iostream_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_iostream_category = {
                let mut __v: std___cpp2rust_iostream_category = ZeroInitialization::zero_init();
                std___cpp2rust_iostream_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_57),
                ))
            });
            __static
        }
    });
static mut synced_90: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { true });
static mut next_91: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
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
            let mut c: i32 = char_traits_to_int_type_92(LvalueRef::bind(&(*(*this).gptr_))) as i32;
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
            char_traits_to_int_type_92(LvalueRef::bind(&(*(*this).gptr_))) as i32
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
            return char_traits_to_int_type_92(LvalueRef::bind(&c)) as i32;
        }
        return std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_92(LvalueRef::bind(&c)) as i32,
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
                char_traits_copy_93(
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
                temporary!(__tmp_48: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_48 = char_traits_eof_94() as i32);
                    char_traits_eq_int_type_95(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_48))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_96(LvalueRef::bind(&c)) as libc::c_char;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_94() as i32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        if {
            temporary!(__tmp_49: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_50: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_49 = std_basic_streambuf_char__std_char_traits_char__::underflow_virtual(
                        LvalueRef::bind(this),
                    )
                );
                temporary!(__tmp_50 = char_traits_eof_94() as i32);
                char_traits_eq_int_type_95(
                    LvalueRef::bind(&mut __tmp_49),
                    LvalueRef::bind(&mut __tmp_50),
                )
            }
        } {
            return char_traits_eof_94() as i32;
        }
        let mut c: i32 = char_traits_to_int_type_92(LvalueRef::bind(&(*(*this).gptr_))) as i32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__;
        return char_traits_eof_94() as i32;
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
                char_traits_copy_93(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_51: i32 = ZeroInitialization::zero_init());
                temporary!(__tmp_52: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_51 =
                            std_basic_streambuf_char__std_char_traits_char__::overflow_virtual(
                                LvalueRef::bind(this),
                                char_traits_to_int_type_92(LvalueRef::bind(
                                    &(*chars.offset((written) as isize))
                                ),) as i32,
                            )
                    );
                    temporary!(__tmp_52 = char_traits_eof_94() as i32);
                    char_traits_eq_int_type_95(
                        LvalueRef::bind(&mut __tmp_51),
                        LvalueRef::bind(&mut __tmp_52),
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
        return char_traits_eof_94() as i32;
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
            let mut c: u32 = char_traits_to_int_type_97(LvalueRef::bind(&(*(*this).gptr_))) as u32;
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
            char_traits_to_int_type_97(LvalueRef::bind(&(*(*this).gptr_))) as u32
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
            return char_traits_to_int_type_97(LvalueRef::bind(&c)) as u32;
        }
        return std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual(
            LvalueRef::bind(this),
            char_traits_to_int_type_97(LvalueRef::bind(&c)) as u32,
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
                char_traits_copy_98(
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
                temporary!(__tmp_53: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_53 = char_traits_eof_99() as u32);
                    char_traits_eq_int_type_100(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_53))
                }
            } {
                break;
            }
            (*chars.offset((read) as isize)) =
                char_traits_to_char_type_101(LvalueRef::bind(&c)) as i32;
            read.prefix_inc();
        }
        return read;
    }
    unsafe fn underflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_99() as u32;
    }
    unsafe fn uflow(this: LvalueRef<Self>) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        if {
            temporary!(__tmp_54: u32 = ZeroInitialization::zero_init());
            temporary!(__tmp_55: u32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_54 =
                        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::underflow_virtual(
                            LvalueRef::bind(this),
                        )
                );
                temporary!(__tmp_55 = char_traits_eof_99() as u32);
                char_traits_eq_int_type_100(
                    LvalueRef::bind(&mut __tmp_54),
                    LvalueRef::bind(&mut __tmp_55),
                )
            }
        } {
            return char_traits_eof_99() as u32;
        }
        let mut c: u32 = char_traits_to_int_type_97(LvalueRef::bind(&(*(*this).gptr_))) as u32;
        (*this).gptr_.prefix_inc();
        return c;
    }
    unsafe fn pbackfail(this: LvalueRef<Self>, mut _a0: u32) -> u32 {
        let this = this.as_ptr() as *mut std_basic_streambuf_wchar_t__std_char_traits_wchar_t__;
        return char_traits_eof_99() as u32;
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
                char_traits_copy_98(
                    (*this).pptr_,
                    chars.offset((written) as isize),
                    count as usize,
                );
                (*this).pptr_ = ((*this).pptr_).wrapping_add(count as usize);
                written += count;
                continue 'loop_;
            }
            if {
                temporary!(__tmp_56: u32 = ZeroInitialization::zero_init());
                temporary!(__tmp_57: u32 = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_56 = std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::overflow_virtual ( LvalueRef::bind(this ) ,   char_traits_to_int_type_97 ( LvalueRef ::bind ( & ( * chars . offset ( ( written ) as isize ) ) ) , ) as u32   , ) );
                    temporary!(__tmp_57 = char_traits_eof_99() as u32);
                    char_traits_eq_int_type_100(
                        LvalueRef::bind(&mut __tmp_56),
                        LvalueRef::bind(&mut __tmp_57),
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
        return char_traits_eof_99() as u32;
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
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        std_basic_streambuf_char__std_char_traits_char__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_8(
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
    type Pointer = ();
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
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_wchar_t__std_char_traits_wchar_t__;
        std_basic_streambuf_wchar_t__std_char_traits_wchar_t__::sbumpc(LvalueRef::bind(
            &raw mut (*(*this).buffer_),
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_8(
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
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_eq_102(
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
pub unsafe fn operator_eq_103(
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
pub static mut upper_104: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (8)) as u16 });
pub static mut lower_105: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (9)) as u16 });
pub static mut alpha_106: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (10)) as u16 });
pub static mut digit_107: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (11)) as u16 });
pub static mut xdigit_108: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (12)) as u16 });
pub static mut space_109: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (13)) as u16 });
pub static mut print_110: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (14)) as u16 });
pub static mut graph_111: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((((1) << (10)) | ((1) << (11))) | ((1) << (2))) as u16 });
pub static mut cntrl_112: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (1)) as u16 });
pub static mut punct_113: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { ((1) << (2)) as u16 });
pub static mut alnum_114: std::cell::LazyCell<u16> =
    std::cell::LazyCell::new(|| unsafe { (((1) << (10)) | ((1) << (11))) as u16 });
pub static mut blank_115: std::cell::LazyCell<u16> = std::cell::LazyCell::new(|| unsafe { 1_u16 });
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
pub static mut table_size_116: std::cell::LazyCell<usize> =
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
        std::cell::LazyCell::force(&*&raw const table_117);
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut table_117))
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
pub static mut id_32: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
            temporary!(__tmp_58: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_ctype_byname_char_::constructor_2(
                this,
                LvalueRef::bind(temporary!(
                    __tmp_58 = std::slice::from_raw_parts(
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
            let mut __tmp_59 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_59)) {
                ((__tmp_59) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_59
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
pub unsafe fn __cpp2rust_widen_118(
    __return: *mut Vec<libc::c_char>,
    mut text: *const libc::c_char,
) {
    let mut result: Vec<libc::c_char> = vec![0];
    let _dtor_result = DestroyGuard::new(&raw mut result);
    'loop_: while ((*text) as i32) != (('\0' as libc::c_char) as i32) {
        'for_body: {
            {
                let mut __tmp_60 = { (*text) as libc::c_char };
                (result).pop();
                (result).push(__tmp_60);
                (result).push(0)
            };
        }
        text.prefix_inc();
    }
    __return.write(std::mem::replace(&mut result, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_from_locale_119(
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
pub unsafe fn __cpp2rust_character_120(
    mut text: *const libc::c_char,
    mut other: libc::c_char,
) -> libc::c_char {
    let mut chars: Vec<libc::c_char> = vec![0];
    let _dtor_chars = DestroyGuard::new(&raw mut chars);
    __cpp2rust_from_locale_119(text, LvalueRef::bind(&mut chars));
    return if ((chars).len() - 1) == (1_usize) {
        chars[0_usize]
    } else {
        other as libc::c_char
    };
}
pub unsafe fn __cpp2rust_grouping_121(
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
pub static mut id_34: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
        __cpp2rust_widen_118(__return, c"true".as_ptr());
        return;
    }
    unsafe fn do_falsename(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_numpunct_char_;
        __cpp2rust_widen_118(__return, c"false".as_ptr());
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
        if !(__cpp2rust_is_classic_25(LvalueRef::bind(name))) {
            object!(
                characters,
                std___cpp2rust_c_locale::constructor_1(0, LvalueRef::bind(name))
            );
            object!(
                guard,
                std___cpp2rust_c_locale::constructor_1(1, LvalueRef::bind(name))
            );
            (*this).__base.point_ = __cpp2rust_character_120(
                (libc::nl_langinfo((65536_u32) as i32)).cast_const(),
                '.' as libc::c_char,
            );
            let mut separator: *const libc::c_char =
                (libc::nl_langinfo((65537_u32) as i32)).cast_const();
            if ((*separator) as i32) != (('\0' as libc::c_char) as i32) {
                (*this).__base.separator_ =
                    __cpp2rust_character_120(separator, ',' as libc::c_char);
                {
                    temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    {
                        (*this).__base.grouping_ = std::mem::replace(
                            &mut (*(temporary!(
                                __tmp_61,
                                __cpp2rust_grouping_121(
                                    &raw mut __tmp_61,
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
pub unsafe fn __cpp2rust_group_122(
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
                    let mut __tmp_62 = { (&(*digits))[(i).wrapping_sub(1_usize)] };
                    (reversed).pop();
                    (reversed).push(__tmp_62);
                    (reversed).push(0)
                };
                count.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    {
        temporary!(__tmp_63: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_124 ( LvalueRef ::bind ( & mut reversed ) , ) ;
            temporary!(__tmp_63 = CxxAllocator::zero_init());
            basic_string_construct_125(__return, _first, _last, LvalueRef::bind(&mut __tmp_63))
        }
    };
    return;
}
pub unsafe fn __cpp2rust_put_126(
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
        operator_bitand_46(_a, 176 as std__Ios_Fmtflags)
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
pub static mut id_36: std::cell::LazyCell<std_locale_id> = std::cell::LazyCell::new(|| unsafe {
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
            operator_bitand_46(_a, 1 as std__Ios_Fmtflags)
        }) as i32)
            == (((0) as std__Ios_Fmtflags) as i32)
        {
            return std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___::do_put_12_virtual ( LvalueRef::bind(this ) , out , LvalueRef ::bind ( stream ) , fill ,   value as i64   , ) ;
        }
        let names: *const std_numpunct_char_ = (use_facet_38(LvalueRef::bind(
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
                __cpp2rust_put_126(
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
                    operator_bitand_46(_a, {
                        let _a: std__Ios_Fmtflags = {
                            let _a: std__Ios_Fmtflags = 74 as std__Ios_Fmtflags;
                            operator_bitor_47(_a, 16384 as std__Ios_Fmtflags)
                        };
                        operator_bitnot_48(_a)
                    })
                };
                operator_bitor_47(_a, 8 as std__Ios_Fmtflags)
            };
            operator_bitor_47(_a, 512 as std__Ios_Fmtflags)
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
            operator_bitand_46(_a, flag)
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
            operator_bitand_46(_a, 74 as std__Ios_Fmtflags)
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
            operator_bitand_46(_a, 74 as std__Ios_Fmtflags)
        };
        let kinds: *const std_ctype_char_ = (use_facet_37(LvalueRef::bind(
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
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rbegin_123 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = basic_string_rend_124 ( LvalueRef ::bind ( & mut reversed ) , ) ;
                temporary!(__tmp_68 = CxxAllocator::zero_init());
                basic_string_construct_125(digits, _first, _last, LvalueRef::bind(&mut __tmp_68))
            }
        });
        let marks: *const std_numpunct_char_ = (use_facet_38(LvalueRef::bind(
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
                        __cpp2rust_group_122(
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
                        basic_string_insert_127(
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
                __cpp2rust_put_126(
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
            operator_bitand_46(_a, 260 as std__Ios_Fmtflags)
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
        let kinds: *const std_ctype_char_ = (use_facet_37(LvalueRef::bind(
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
        let marks: *const std_numpunct_char_ = (use_facet_38(LvalueRef::bind(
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
                                __cpp2rust_group_122(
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
        return __cpp2rust_put_126(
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
            operator_bitand_46(_a, 260 as std__Ios_Fmtflags)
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
        let kinds: *const std_ctype_char_ = (use_facet_37(LvalueRef::bind(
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
        let marks: *const std_numpunct_char_ = (use_facet_38(LvalueRef::bind(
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
                                __cpp2rust_group_122(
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
        return __cpp2rust_put_126(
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
static mut table_117: std::cell::LazyCell<std___cpp2rust_ctype_table> =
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
                operator_bitor_54(_a, 1 as std__Ios_Iostate)
            }
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            let _b: std__Ios_Iostate = (*this).__base.state_;
            operator_bitand_53(_a, _b)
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
                                __tmp_90 = make_error_code_41(std_io_errc_stream,)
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
                operator_bitor_54(_a, state)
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
            operator_bitand_53(_a, 1 as std__Ios_Iostate)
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
                &raw const (*((use_facet_37(LvalueRef::bind(&(*this).__base.locale_))).as_ptr()
                    as *const std_ctype_char_)),
            ),
            c,
        );
    }
    pub unsafe fn __set_bad(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_ios_char__std_char_traits_char__;
        {
            let _a: *mut std__Ios_Iostate = &mut (*this).__base.state_;
            operator_bitor_assign_55(LvalueRef::bind(_a), 1 as std__Ios_Iostate)
        };
        if (({
            let _a: std__Ios_Iostate = (*this).__base.exceptions_;
            operator_bitand_53(_a, 1 as std__Ios_Iostate)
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
            operator_bitor_assign_55(LvalueRef::bind(_a), state)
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
            operator_bitor_47(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_79)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_76)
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
            operator_bitor_47(_a, 2 as std__Ios_Fmtflags)
        };
        (*this).__base.precision_ = 6_isize;
        (*this).__base.width_ = 0_isize;
        (*this).__base.exceptions_ = 0 as std__Ios_Iostate;
        (*this).tie_ = std::ptr::null_mut();
        (*this).has_fill_ = false;
        (*this).buffer_ = buffer;
        (*this).__base.state_ = if !((buffer).is_null()) {
            *std::cell::LazyCell::force_mut(&mut *&raw mut goodbit_79)
        } else {
            *std::cell::LazyCell::force_mut(&mut *&raw mut badbit_76)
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
            operator_bitand_46(_a, 8192 as std__Ios_Fmtflags)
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
            (std_basic_ostream_char__std_char_traits_char__::__insert_38__Bool(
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
            (std_basic_ostream_char__std_char_traits_char__::__insert_38_unsigned_long(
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
                    operator_bitand_46(_a, 176 as std__Ios_Fmtflags)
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
    unsafe fn __pad(this: LvalueRef<Self>, mut n: isize) -> bool {
        let this = this.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
        let mut fill: libc::c_char = std_basic_ios_char__std_char_traits_char__::fill_19(
            LvalueRef::bind(&raw const (*(*this).__vbase_ptr)),
        );
        'loop_: while (n) > (0_isize) {
            'for_body: {
                if {
                    temporary!(__tmp_91: i32 = ZeroInitialization::zero_init());
                    temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_91 = std_basic_streambuf_char__std_char_traits_char__::sputc ( LvalueRef::bind(&raw mut ( * std_basic_ios_char__std_char_traits_char__::rdbuf_16 ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) ) , ) ) ) , fill , ) );
                        temporary!(__tmp_92 = char_traits_eof_94() as i32);
                        char_traits_eq_int_type_95(
                            LvalueRef::bind(&mut __tmp_91),
                            LvalueRef::bind(&mut __tmp_92),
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
    unsafe fn __insert_38_unsigned_long(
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
                    temporary!(__tmp_93: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_93 = {
                                let __object = &raw const ( * ((use_facet_39 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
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
    unsafe fn __insert_38__Bool(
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
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        LvalueRef::bind(&mut (*this))
                    )
                );
                if {
                    temporary!(__tmp_94: std_ostreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
                    std_ostreambuf_iterator_char__std_char_traits_char__::failed(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_94 = {
                                let __object = &raw const ( * ((use_facet_39 ( LvalueRef ::bind (  (std_ios_base::_M_getloc ( LvalueRef::bind(&raw const ( * ( * this ) . __vbase_ptr ) . __base ) , ) ).as_ptr() as *const std_locale   ) , ) ).as_ptr() as *const std_num_put_char__std_ostreambuf_iterator_char__std_char_traits_char___ ) ) ;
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
pub unsafe fn operator_shl_128(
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
pub unsafe fn operator_shl_11(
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
pub unsafe fn operator_eq_129(
    _a0: LvalueRef<Const<std_to_chars_result>>,
    _a1: LvalueRef<Const<std_to_chars_result>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const std_to_chars_result;
    let _a1 = _a1.as_ptr() as *const std_to_chars_result;
    return (((*_a0).ptr) == ((*_a1).ptr)) && (((*_a0).ec) == ((*_a1).ec));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_to_chars_result {
    pub ptr: *mut libc::c_char,
    pub ec: std_errc,
}
pub type std_chars_format = i32;
pub const std_chars_format_scientific: std_chars_format = 1;
pub const std_chars_format_fixed: std_chars_format = 2;
pub const std_chars_format_hex: std_chars_format = 4;
pub const std_chars_format_general: std_chars_format = 3;
pub unsafe fn to_chars_130(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: i32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0)) {
        __do_while = false;
        let mut digit: i32 = (value) % (base);
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = ((value) / (base)) as i32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn to_chars_131(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: u32,
    mut base: i32,
) -> std_to_chars_result {
    let mut digits: [libc::c_char; 33] = [0 as libc::c_char; 33];
    let mut size: i32 = 0;
    let mut negative: bool = (value) < (0_u32);
    let mut __do_while = true;
    'loop_: while __do_while || ((value) != (0_u32)) {
        __do_while = false;
        let mut digit: i32 = ((value).wrapping_rem(base as u32)) as i32;
        if (digit) < (0) {
            digit = -digit;
        }
        digits[(size.postfix_inc()) as usize] = if (digit) < (10) {
            (('0' as libc::c_char) as i32) + (digit)
        } else {
            ((('a' as libc::c_char) as i32) + (digit)) - (10)
        } as libc::c_char;
        value = (value).wrapping_div(base as u32) as u32;
    }
    if negative {
        digits[(size.postfix_inc()) as usize] = '-' as libc::c_char;
    }
    if (((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (size as i64)
    {
        return std_to_chars_result {
            ptr: last,
            ec: std_errc_value_too_large,
        };
    }
    'loop_: while (size) > (0) {
        (*first.postfix_inc()) = digits[(*size.prefix_dec()) as usize];
    }
    return std_to_chars_result {
        ptr: first,
        ec: 0_i32,
    };
}
pub unsafe fn __charconv_parse_132(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f32,
) -> f32 {
    return libc::strtof(s, end);
}
pub unsafe fn __charconv_parse_133(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_parse_134(
    mut s: *const libc::c_char,
    mut end: *mut *mut libc::c_char,
    mut _a2: f64,
) -> f64 {
    return libc::strtod(s, end);
}
pub unsafe fn __charconv_print_135(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 5] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libc::snprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        precision,
        value,
    );
}
pub unsafe fn __charconv_print_136(
    mut s: *mut libc::c_char,
    mut n: usize,
    mut format: libc::c_char,
    mut precision: i32,
    mut value: f64,
) -> i32 {
    let spec: [libc::c_char; 6] = [
        '%' as libc::c_char,
        '.' as libc::c_char,
        '*' as libc::c_char,
        'L' as libc::c_char,
        format,
        '\0' as libc::c_char,
    ];
    return libcc2rs::unsafe_va::vsnprintf(
        s as *mut libc::c_char,
        n as usize,
        spec.as_ptr() as *const libc::c_char,
        [(precision).into(), (value).into()].as_ptr(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_decimal {
    pub digits: [libc::c_char; 40],
    pub size: i32,
    pub exponent: i32,
}
pub unsafe fn __charconv_next_137(mut text: *mut libc::c_char) -> bool {
    let mut p: *mut libc::c_char = text;
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        p.prefix_inc();
    }
    'loop_: while (p) != (text) {
        p.prefix_dec();
        if ((*p) as i32) == (('.' as libc::c_char) as i32) {
            continue 'loop_;
        }
        if ((*p) as i32) != (('9' as libc::c_char) as i32) {
            (*p).prefix_inc();
            return true;
        }
        (*p) = '0' as libc::c_char;
    }
    return false;
}
pub unsafe fn __charconv_shortest_138(mut value: f32) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexpf(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64 as f32);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_135(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_132(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_137(text.as_mut_ptr()))
                    && ((__charconv_parse_132(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f32,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_139(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_135(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_133(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_137(text.as_mut_ptr()))
                    && ((__charconv_parse_133(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
pub unsafe fn __charconv_shortest_140(mut value: f64) -> std___charconv_decimal {
    let mut result: std___charconv_decimal = <std___charconv_decimal>::default();
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut exponent: i32 = 0;
    let mut power: bool = ({
        let (__result, __out) = libcc2rs::math::frexp(value);
        *(&mut exponent as *mut i32) = __out;
        __result
    }) == (0.5_f64);
    {
        let mut precision: i32 = 0;
        'loop_: while true {
            'for_body: {
                {
                    let _s: *mut libc::c_char = text.as_mut_ptr();
                    let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
                    __charconv_print_136(_s, _n, 'e' as libc::c_char, precision, value as f64)
                };
                if ((precision) >= (36))
                    || ((__charconv_parse_134(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
                if (power)
                    && (__charconv_next_137(text.as_mut_ptr()))
                    && ((__charconv_parse_134(
                        (text.as_mut_ptr()).cast_const(),
                        std::ptr::null_mut(),
                        0_f64,
                    )) == (value))
                {
                    break 'loop_;
                }
            }
            precision.prefix_inc();
        }
    }
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    'loop_: while ((*p) as i32) != (('e' as libc::c_char) as i32) {
        'for_body: {
            if (((*p) as i32) >= (('0' as libc::c_char) as i32))
                && (((*p) as i32) <= (('9' as libc::c_char) as i32))
            {
                result.digits[(result.size.postfix_inc()) as usize] = *p;
            }
        }
        p.prefix_inc();
    }
    result.exponent = (libc::atoi(p.offset((1) as isize))) + (1);
    'loop_: while ((result.size) > (1))
        && ((result.digits[((result.size) - (1)) as usize] as i32)
            == (('0' as libc::c_char) as i32))
    {
        result.size.prefix_dec();
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___charconv_output {
    pub first: *mut libc::c_char,
    pub last: *mut libc::c_char,
    pub failed: bool,
}
impl std___charconv_output {
    pub unsafe fn put_1(this: LvalueRef<Self>, mut c: libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        if ((*this).first) == ((*this).last) {
            (*this).failed = true;
        } else {
            (*(*this).first.postfix_inc()) = c;
        }
    }
    pub unsafe fn put_2(this: LvalueRef<Self>, mut s: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___charconv_output;
        'loop_: while ((*s) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(this), *s);
            }
            s.prefix_inc();
        }
    }
    pub unsafe fn result(this: LvalueRef<Const<Self>>) -> std_to_chars_result {
        let this = this.as_ptr() as *const std___charconv_output;
        return std_to_chars_result {
            ptr: if (*this).failed {
                (*this).last
            } else {
                (*this).first
            },
            ec: if (*this).failed {
                std_errc_value_too_large
            } else {
                0_i32
            },
        };
    }
}
pub unsafe fn __charconv_put_special_141(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f32>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f32;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_142(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_special_143(
    out: LvalueRef<std___charconv_output>,
    value: LvalueRef<f64>,
) -> bool {
    let out = out.as_ptr() as *mut std___charconv_output;
    let value = value.as_ptr() as *mut f64;
    if (*value).is_sign_negative() {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '-' as libc::c_char);
        (*value) = -(*value);
    }
    if (*value).is_nan() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"nan".as_ptr());
        return true;
    }
    if (*value).is_infinite() {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut (*out)), c"inf".as_ptr());
        return true;
    }
    return false;
}
pub unsafe fn __charconv_put_exponent_144(
    out: LvalueRef<std___charconv_output>,
    mut letter: libc::c_char,
    mut exponent: i32,
    mut min_digits: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), letter);
    std___charconv_output::put_1(
        LvalueRef::bind(&raw mut (*out)),
        if (exponent) < (0) {
            '-' as libc::c_char
        } else {
            '+' as libc::c_char
        },
    );
    let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
    let mut end: *mut libc::c_char = ({
        let _first: *mut libc::c_char = digits.as_mut_ptr();
        let _last: *mut libc::c_char = digits
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 8]>()) as isize);
        to_chars_130(
            _first,
            _last,
            if (exponent) < (0) {
                -exponent
            } else {
                exponent
            },
            10,
        )
    })
    .ptr;
    if (((end as usize)
        .wrapping_sub(digits.as_mut_ptr() as usize)
        .cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64)
        < (min_digits as i64)
    {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '0' as libc::c_char);
    }
    {
        let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
        'loop_: while (p) != ((end).cast_const()) {
            'for_body: {
                std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
            }
            p.prefix_inc();
        }
    }
}
pub unsafe fn __charconv_put_hex_145(
    out: LvalueRef<std___charconv_output>,
    mut value: f32,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbnf(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_135(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    if (true) && ((precision) >= (0)) && ((value) != (0_f32)) && ((value) < (f32::MIN_POSITIVE)) {
        let mut bits: u32 = (libcc2rs::math::scalbnf(value, (126) + (24))) as u32;
        if (precision) < (6) {
            let mut unit: u32 = (1_u32) << ((4) * ((6) - (precision)));
            let mut rest: u32 = (bits).wrapping_rem(unit);
            bits = (bits).wrapping_sub(rest);
            if ((rest) > ((unit).wrapping_div(2_u32)))
                || (((rest) == ((unit).wrapping_div(2_u32)))
                    && ((((bits).wrapping_div(unit)).wrapping_rem(2_u32)) == (1_u32)))
            {
                bits = (bits).wrapping_add(unit);
            }
        }
        std___charconv_output::put_1(
            LvalueRef::bind(&raw mut (*out)),
            ((('0' as libc::c_char) as u32).wrapping_add((bits) >> (24))) as libc::c_char,
        );
        if (precision) > (0) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), '.' as libc::c_char);
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (precision) {
                'for_body: {
                    bits = ((bits) & (16777215_u32)) << (4);
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut (*out)),
                        *c"0123456789abcdef"
                            .as_ptr()
                            .offset(((bits) >> (24)) as isize),
                    );
                }
                i.prefix_inc();
            }
        }
        __charconv_put_exponent_144(LvalueRef::bind(out), 'p' as libc::c_char, -126_i32, 1);
        return;
    }
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_144(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_146(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if false {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libc::snprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            value as f64,
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_135(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_144(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_put_hex_147(
    out: LvalueRef<std___charconv_output>,
    mut value: f64,
    mut precision: i32,
) {
    let out = out.as_ptr() as *mut std___charconv_output;
    let mut scale: i32 = 0;
    if ((precision) < (0)) && ((value) != (0_f64)) && ((value) < (f64::MIN_POSITIVE)) {
        scale = 200;
        value = libcc2rs::math::scalbn(value, scale);
    }
    let mut text: [libc::c_char; 64] = [0 as libc::c_char; 64];
    let mut format: *const libc::c_char = if true {
        c"%La".as_ptr()
    } else {
        c"%a".as_ptr()
    };
    let mut p: *const libc::c_char = (text.as_mut_ptr()).cast_const();
    let mut exponent: i32 = 0;
    if (precision) > (40) {
        precision = 40;
    }
    if (precision) < (0) {
        libcc2rs::unsafe_va::vsnprintf(
            text.as_mut_ptr() as *mut libc::c_char,
            ::std::mem::size_of::<[libc::c_char; 64]>() as usize,
            format as *const libc::c_char,
            [(value as f64).into()].as_ptr(),
        );
    } else {
        {
            let _s: *mut libc::c_char = text.as_mut_ptr();
            let _n: usize = ::std::mem::size_of::<[libc::c_char; 64]>();
            __charconv_print_136(_s, _n, 'a' as libc::c_char, precision, value as f64)
        };
    }
    {}
    p = (p).wrapping_add((2 as i32) as usize);
    'loop_: while ((*p) as i32) != (('p' as libc::c_char) as i32) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut (*out)), *p);
        }
        p.prefix_inc();
    }
    exponent = (libc::atoi(p.offset((1) as isize))) - (scale);
    __charconv_put_exponent_144(LvalueRef::bind(out), 'p' as libc::c_char, exponent, 1);
}
pub unsafe fn __charconv_to_chars_148(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_141(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_145(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_138(value);
    let mut exponent: i32 = if (value) == (0_f32) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_144(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_135(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_135(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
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
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_149(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_142(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_146(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_139(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_144(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_135(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_135(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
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
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_150(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut plain: bool,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_143(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_147(LvalueRef::bind(&mut out), value, -1_i32);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    let mut decimal: std___charconv_decimal = __charconv_shortest_140(value);
    let mut exponent: i32 = if (value) == (0_f64) {
        0
    } else {
        (decimal.exponent) - (1)
    };
    let mut scientific: bool = (format) == (std_chars_format_scientific);
    if (plain) || ((format) == (0_i32)) {
        let mut point: i32 = ((decimal.size) > (1)) as i32;
        let mut with_exponent: i32 = ((decimal.size) + (point))
            + (if ((exponent) >= (100)) || ((exponent) <= (-100_i32)) {
                5
            } else {
                4
            });
        let mut without: i32 = if (exponent) < (0) {
            ((decimal.size) + (1)) - (exponent)
        } else {
            if ((exponent) + (1)) >= (decimal.size) {
                (exponent) + (1)
            } else {
                (decimal.size) + (1)
            }
        };
        scientific = (with_exponent) < (without);
    } else if (format) == (std_chars_format_general) {
        scientific = ((exponent) < (-4_i32)) || ((exponent) >= (6));
    }
    if scientific {
        std___charconv_output::put_1(LvalueRef::bind(&raw mut out), decimal.digits[(0) as usize]);
        if (decimal.size) > (1) {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '.' as libc::c_char);
            {
                let mut i: i32 = 1;
                'loop_: while (i) < (decimal.size) {
                    'for_body: {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            decimal.digits[(i) as usize],
                        );
                    }
                    i.prefix_inc();
                }
            }
        }
        __charconv_put_exponent_144(LvalueRef::bind(&mut out), 'e' as libc::c_char, exponent, 2);
    } else if (exponent) < (0) {
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), c"0.".as_ptr());
        {
            let mut i: i32 = -1_i32;
            'loop_: while (i) > (exponent) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        '0' as libc::c_char,
                    );
                }
                i.prefix_dec();
            }
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    } else if ((exponent) + (1)) > (decimal.size) {
        let mut size: i32 = __charconv_print_136(
            std::ptr::null_mut(),
            0_usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        let mut text: *mut libc::c_char = Box::leak(
            (0..(((size) + (1)) as usize))
                .map(|_| (0 as libc::c_char))
                .collect::<Box<[libc::c_char]>>(),
        )
        .as_mut_ptr();
        __charconv_print_136(
            text,
            ((size) + (1)) as usize,
            'f' as libc::c_char,
            0,
            value as f64,
        );
        std___charconv_output::put_2(LvalueRef::bind(&raw mut out), (text).cast_const());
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
    } else {
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (decimal.size) {
                'for_body: {
                    if (i) == ((exponent) + (1)) {
                        std___charconv_output::put_1(
                            LvalueRef::bind(&raw mut out),
                            '.' as libc::c_char,
                        );
                    }
                    std___charconv_output::put_1(
                        LvalueRef::bind(&raw mut out),
                        decimal.digits[(i) as usize],
                    );
                }
                i.prefix_inc();
            }
        }
    }
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_151(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_141(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_145(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_135(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_135(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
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
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_152(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_142(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_146(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_135(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_135(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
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
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn __charconv_to_chars_153(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    let mut out: std___charconv_output = std___charconv_output {
        first: first,
        last: last,
        failed: false,
    };
    if __charconv_put_special_143(LvalueRef::bind(&mut out), LvalueRef::bind(&mut value)) {
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (format) == (std_chars_format_hex) {
        __charconv_put_hex_147(LvalueRef::bind(&mut out), value, precision);
        return std___charconv_output::result(LvalueRef::bind(&raw const out));
    }
    if (precision) < (0) {
        precision = 6;
    };
    let mut letter: libc::c_char = if (format) == (std_chars_format_scientific) {
        'e' as libc::c_char
    } else {
        if (format) == (std_chars_format_fixed) {
            'f' as libc::c_char
        } else {
            'g' as libc::c_char
        }
    };
    let mut zeros: i32 = 0;
    if (precision) > (1100) {
        zeros = if (letter as i32) == (('g' as libc::c_char) as i32) {
            0
        } else {
            (precision) - (1100)
        };
        precision = 1100;
    }
    let mut size: i32 = __charconv_print_136(
        std::ptr::null_mut(),
        0_usize,
        letter,
        precision,
        value as f64,
    );
    let mut text: *mut libc::c_char = Box::leak(
        (0..(((size) + (1)) as usize))
            .map(|_| (0 as libc::c_char))
            .collect::<Box<[libc::c_char]>>(),
    )
    .as_mut_ptr();
    __charconv_print_136(
        text,
        ((size) + (1)) as usize,
        letter,
        precision,
        value as f64,
    );
    let mut p: *const libc::c_char = (text).cast_const();
    'loop_: while (((*p) as i32) != (('\0' as libc::c_char) as i32))
        && (((zeros) == (0)) || (((*p) as i32) != (('e' as libc::c_char) as i32)))
    {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), *p);
        }
        p.prefix_inc();
    }
    'loop_: while ((zeros) > (0)) && (!(out.failed)) {
        'for_body: {
            std___charconv_output::put_1(LvalueRef::bind(&raw mut out), '0' as libc::c_char);
        }
        zeros.prefix_dec();
    }
    std___charconv_output::put_2(LvalueRef::bind(&raw mut out), p);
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
    return std___charconv_output::result(LvalueRef::bind(&raw const out));
}
pub unsafe fn to_chars_154(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
) -> std_to_chars_result {
    return __charconv_to_chars_148(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_155(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_148(first, last, value, format, false);
}
pub unsafe fn to_chars_156(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f32,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_151(first, last, value, format, precision);
}
pub unsafe fn to_chars_157(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_149(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_158(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_149(first, last, value, format, false);
}
pub unsafe fn to_chars_159(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_152(first, last, value, format, precision);
}
pub unsafe fn to_chars_160(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
) -> std_to_chars_result {
    return __charconv_to_chars_150(first, last, value, 0_i32, true);
}
pub unsafe fn to_chars_161(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
) -> std_to_chars_result {
    return __charconv_to_chars_150(first, last, value, format, false);
}
pub unsafe fn to_chars_162(
    mut first: *mut libc::c_char,
    mut last: *mut libc::c_char,
    mut value: f64,
    mut format: std_chars_format,
    mut precision: i32,
) -> std_to_chars_result {
    return __charconv_to_chars_153(first, last, value, format, precision);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_monostate {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_format_error {
    pub __base: std_runtime_error,
}
impl std_format_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_format_error>(c"St12format_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_format_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_format_error, __base.__base) as *mut std_format_error;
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
impl std_format_error {
    unsafe fn delete_virtual(__p: *mut std_format_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_format_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_format_error>) {
        let __p = this.as_ptr() as *mut std_format_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_format_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_runtime_error::constructor_1(&raw mut (*this).__base, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_runtime_error::constructor_2(&raw mut (*this).__base, what);
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_format_error>>) {
        let _a0 = _a0.as_ptr() as *const std_format_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_format_error>) {
        let _a0 = _a0.as_ptr() as *mut std_format_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_format_error::__VTABLE_0));
    }
}
pub unsafe fn __throw_format_error_163(mut what: *const libc::c_char) {
    ::libcc2rs::throw_unsafe(
        {
            let __p: *mut std_format_error = Box::leak(Box::new(<std_format_error>::zero_init()));
            std_format_error::constructor_2(__p, what);
            __p
        },
        "format_error",
        [
            ("St12format_error", |__p| Box::new(__p)),
            ("St13runtime_error", |__p| {
                Box::new(base_ptr!(__p, __base) as *mut std_runtime_error)
            }),
            ("St9exception", |__p| {
                Box::new(base_ptr!(__p, __base.__base) as *mut std_exception)
            }),
        ],
    );
}
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_parse_context_char_ {
    _M_begin: *const libc::c_char,
    _M_end: *const libc::c_char,
    _M_next: usize,
    _M_indexing: i32,
}
impl std_basic_format_parse_context_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut format: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: usize,
    ) {
        (&raw mut (*this)._M_begin).write(
            std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                &raw const format,
            )),
        );
        (&raw mut (*this)._M_end).write(std_basic_string_view_char__std_char_traits_char__::end(
            LvalueRef::bind(&raw const format),
        ));
        (&raw mut (*this)._M_next).write(0_usize);
        (&raw mut (*this)._M_indexing).write(0);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_begin;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_format_parse_context_char_;
        return (*this)._M_end;
    }
    pub unsafe fn advance_to(this: LvalueRef<Self>, mut it: *const libc::c_char) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        (*this)._M_begin = it;
    }
    pub unsafe fn next_arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 1);
        return (*this)._M_next.postfix_inc();
    }
    pub unsafe fn check_arg_id(this: LvalueRef<Self>, mut _a0: usize) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        std_basic_format_parse_context_char_::_M_set_indexing(LvalueRef::bind(this), 2);
    }
    unsafe fn _M_set_indexing(this: LvalueRef<Self>, mut indexing: i32) {
        let this = this.as_ptr() as *mut std_basic_format_parse_context_char_;
        if (((*this)._M_indexing) != (0)) && (((*this)._M_indexing) != (indexing)) {
            __throw_format_error_163(
                c"format error: conflicting indexing style in format string".as_ptr(),
            );
        }
        (*this)._M_indexing = indexing;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_bool__char_ {
    pub __base: std___format___integer_formatter_char___s__,
}
impl std_formatter_bool__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: bool,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_bool__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) != (('s' as libc::c_char) as i32))
            && (((*this).__base._M_spec.type_ as i32) != (0))
        {
            return std___format___integer_formatter_char___s__::_M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   value as u32   , LvalueRef ::bind ( context ) , ) ;
        }
        if (*this).__base._M_spec.localized {
            object!(loc, std_locale, |loc| {
                std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::locale ( LvalueRef::bind(&raw mut ( * context ) ) , loc , )
            });
            let punct: *const std_numpunct_char_ =
                (use_facet_38(LvalueRef::bind(&loc))).as_ptr() as *const std_numpunct_char_;
            object!(text, Vec<libc::c_char>, |text| if value {
                std_numpunct_char_::truename(LvalueRef::bind(&raw const (*punct)), text);
            } else {
                std_numpunct_char_::falsename(LvalueRef::bind(&raw const (*punct)), text);
            });
            return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_164 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        object!(
            name,
            std_basic_string_view_char__std_char_traits_char__::constructor_4(if value {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            })
        );
        object!(text, Vec<libc::c_char>, |text| {
            temporary!(__tmp_95: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                let _first: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                        &raw const name,
                    ));
                let _last: *const libc::c_char =
                    std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                        &raw const name,
                    ));
                temporary!(__tmp_95 = CxxAllocator::zero_init());
                basic_string_construct_165(text, _first, _last, LvalueRef::bind(&mut __tmp_95))
            }
        });
        return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , basic_string_convert_164 ( LvalueRef ::bind ( & text ) , ) , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_bool__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_bool__char_ {
                __base: <std___format___integer_formatter_char___s__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_char__char_ {
    pub __base: std___format___integer_formatter_char___c__,
}
impl std_formatter_char__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_char__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if (((*this).__base._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (('?' as libc::c_char) as i32))
            || (((*this).__base._M_spec.type_ as i32) == (0))
        {
            return std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , c , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) ,   c as u8   , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_char__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_char__char_ {
                __base: <std___format___integer_formatter_char___c__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_unsigned___int128__char_ {
    pub __base: std___format___integer_formatter_char___d__,
}
impl std_formatter_unsigned___int128__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_unsigned___int128__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___integer_formatter_char___d__::_M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_unsigned___int128__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_unsigned___int128__char_ {
                __base: <std___format___integer_formatter_char___d__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_float__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_float__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_float__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_float__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_float__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_long_double__char_ {
    pub __base: std___format___float_formatter_char_,
}
impl std_formatter_long_double__char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_long_double__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___float_formatter_char_::_M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , value , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_long_double__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_long_double__char_ {
                __base: <std___format___float_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub __base: std___format___string_formatter_char_,
}
impl std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_1_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr()
            as *const std_formatter_std_basic_string_view_char__std_char_traits_char____char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return std___format___string_formatter_char_::format_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * this ) . __base ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const text ) , ) , std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(&raw const text ) , ) ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
}
impl Default for std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_std_basic_string_view_char__std_char_traits_char____char_ {
                __base: <std___format___string_formatter_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_formatter_const_void_ptr__char_ {
    _M_spec: std___format___spec,
}
impl std_formatter_const_void_ptr__char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std_formatter_const_void_ptr__char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"pP".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_2_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut pointer: *const ::libc::c_void,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_formatter_const_void_ptr__char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut buffer: [libc::c_char; 18] = [0 as libc::c_char; 18];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 18]>()) as isize);
        let mut begin: *mut libc::c_char = __write_digits_166(
            end,
            (pointer as u64) as u128,
            16_u32,
            ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32),
        );
        (*(*begin.prefix_dec())) =
            if ((*this)._M_spec.type_ as i32) == (('P' as libc::c_char) as i32) {
                'X' as libc::c_char
            } else {
                'x' as libc::c_char
            };
        (*(*begin.prefix_dec())) = '0' as libc::c_char;
        return __write_number_167(
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            },
            2_usize,
            true,
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
}
impl Default for std_formatter_const_void_ptr__char_ {
    fn default() -> Self {
        unsafe {
            std_formatter_const_void_ptr__char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : *const ::libc::c_void , _M_format : Option<unsafe fn(LvalueRef<std_basic_format_parse_context_char_ >,LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,*const ::libc::c_void ,)> , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { pub unsafe fn format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;   { let _arg2: *const ::libc::c_void  = ( * this ) . _M_object ; (   ( * this ) . _M_format   ) .unwrap() ( LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , _arg2 , ) }   ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle { _M_object : std::ptr::null() , _M_format : None , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind , _M_char : libc::c_char , _M_signed : i128 , _M_unsigned : u128 , _M_real : f64 , _M_text : std_basic_string_view_char__std_char_traits_char__ , _M_pointer : *const ::libc::c_void , _M_handle : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , }
impl std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_format ( this: LvalueRef<Const<Self>> , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ;
;
switch! ( match ( * this ) . _M_kind { __v if __v == std___format___kind_none  => { __invalid_arg_id_168 ( ) ;
}, __v if __v == std___format___kind_boolean  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6__Bool (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_character  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_char ( ( * this ) . _M_char , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_integer || __v == std___format___kind_long_integer || __v == std___format___kind_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6___int128 ( ( * this ) . _M_signed , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_unsigned_integer || __v == std___format___kind_unsigned_long_integer || __v == std___format___kind_unsigned_widest_integer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_unsigned___int128 ( ( * this ) . _M_unsigned , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_single  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_float (   ( * this ) . _M_real as f32   , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_long_real  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_long_double ( ( * this ) . _M_real , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_c_string || __v == std___format___kind_string  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_class_std_basic_string_view_char_ ( ( * this ) . _M_text , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_pointer  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_format_6_const_void_ptr ( ( * this ) . _M_pointer , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
return ;
;
}, __v if __v == std___format___kind_handle  => { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle::format ( LvalueRef::bind(&raw const ( * this ) . _M_handle ) , LvalueRef ::bind ( parse ) , LvalueRef ::bind ( context ) , ) ;
},  _ => {} } ) ;
} pub unsafe fn _S_make_3_int ( value: LvalueRef<i32 >, ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let value =  value.as_ptr() as *mut i32  ; ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { arg . _M_kind = if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i32>() )   { std___format___kind_integer } else { if   ( ::std::mem::size_of::<i32>() ) <= ( ::std::mem::size_of::<i64>() )   { std___format___kind_long_integer } else { std___format___kind_widest_integer } } ;
arg . _M_signed =   ( * value ) as i128   ;
} } } } } return arg ;
} pub unsafe fn _S_make_3_const_chararr2arr ( value : *const [ libc::c_char ; 2] , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { ;
;
;
;
let mut arg : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() ;
;
;
{ { { { { { { { arg . _M_kind = std___format___kind_c_string ;
arg . _M_text = { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_4(&raw mut __v, ( * value ) .as_ptr() ) ;
__v } ;
} } } } } } } } return arg ;
} pub unsafe fn _M_visit_4_class__lambda_at_format_1314_23_ ( this: LvalueRef<Const<Self>> , visitor: RvalueRef<FnPtr<Generic> >, ) -> usize { let this =  this.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; let visitor =  visitor.as_ptr() as *mut FnPtr<Generic>  ; ;
;
'switch: { match { ( * this ) . _M_kind  } { __v if __v == std___format___kind_none  => { break 'switch ;
}, __v if __v == std___format___kind_boolean  => { return ( * visitor ) .spec::<fn(bool ,) -> usize >(0) .call (   ( ( * this ) . _M_unsigned ) != ( 0_u128 )   , ) ;
}, __v if __v == std___format___kind_character  => { return ( * visitor ) .spec::<fn(libc::c_char ,) -> usize >(1) .call ( ( * this ) . _M_char , ) ;
}, __v if __v == std___format___kind_integer  => { return ( * visitor ) .spec::<fn(i32 ,) -> usize >(2) .call (   ( * this ) . _M_signed as i32   , ) ;
}, __v if __v == std___format___kind_unsigned_integer  => { return ( * visitor ) .spec::<fn(u32 ,) -> usize >(3) .call (   ( * this ) . _M_unsigned as u32   , ) ;
}, __v if __v == std___format___kind_long_integer  => { return ( * visitor ) .spec::<fn(i64 ,) -> usize >(4) .call (   ( * this ) . _M_signed as i64   , ) ;
}, __v if __v == std___format___kind_unsigned_long_integer  => { return ( * visitor ) .spec::<fn(u64 ,) -> usize >(5) .call (   ( * this ) . _M_unsigned as u64   , ) ;
}, __v if __v == std___format___kind_widest_integer  => { return ( * visitor ) .spec::<fn(i128 ,) -> usize >(6) .call ( ( * this ) . _M_signed , ) ;
}, __v if __v == std___format___kind_unsigned_widest_integer  => { return ( * visitor ) .spec::<fn(u128 ,) -> usize >(7) .call ( ( * this ) . _M_unsigned , ) ;
}, __v if __v == std___format___kind_single  => { return ( * visitor ) .spec::<fn(f32 ,) -> usize >(8) .call (   ( * this ) . _M_real as f32   , ) ;
}, __v if __v == std___format___kind_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(9) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_long_real  => { return ( * visitor ) .spec::<fn(f64 ,) -> usize >(10) .call ( ( * this ) . _M_real , ) ;
}, __v if __v == std___format___kind_c_string  => { return ( * visitor ) .spec::<fn(*const libc::c_char ,) -> usize >(11) .call ( std_basic_string_view_char__std_char_traits_char__::data ( LvalueRef::bind(&raw const ( * this ) . _M_text ) , ) , ) ;
}, __v if __v == std___format___kind_string  => { return ( * visitor ) .spec::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize >(12) .call ( ( * this ) . _M_text , ) ;
}, __v if __v == std___format___kind_pointer  => { return ( * visitor ) .spec::<fn(*const ::libc::c_void ,) -> usize >(13) .call ( ( * this ) . _M_pointer , ) ;
}, __v if __v == std___format___kind_handle  => { return ( * visitor ) .spec::<fn(std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle ,) -> usize >(14) .call ( ( * this ) . _M_handle , ) ;
},  _ => {} } } ;
return ( * visitor ) .spec::<fn(std_monostate ,) -> usize >(15) .call ( <std_monostate >::default() , ) ;
} unsafe fn _S_format_6__Bool ( mut value : bool , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_bool__char_ = <std_formatter_bool__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___s__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_bool__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_char ( mut value : libc::c_char , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_char__char_ = <std_formatter_char__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___c__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_char__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6___int128 ( mut value : i128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter___int128__char_ = <std_formatter___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_unsigned___int128 ( mut value : u128 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_unsigned___int128__char_ = <std_formatter_unsigned___int128__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___integer_formatter_char___d__::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_unsigned___int128__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_float ( mut value : f32 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_float__char_ = <std_formatter_float__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_float__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_double__char_ = <std_formatter_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_long_double ( mut value : f64 , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_long_double__char_ = <std_formatter_long_double__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___float_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_long_double__char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_class_std_basic_string_view_char_ ( mut value : std_basic_string_view_char__std_char_traits_char__ , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_std_basic_string_view_char__std_char_traits_char____char_ = <std_formatter_std_basic_string_view_char__std_char_traits_char____char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std___format___string_formatter_char_::parse ( LvalueRef::bind(&raw mut formatter . __base ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_std_basic_string_view_char__std_char_traits_char____char_::format_1_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} unsafe fn _S_format_6_const_void_ptr ( mut value : *const ::libc::c_void , parse: LvalueRef<std_basic_format_parse_context_char_ >, context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >, ) { let parse =  parse.as_ptr() as *mut std_basic_format_parse_context_char_  ; let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; let mut formatter : std_formatter_const_void_ptr__char_ = <std_formatter_const_void_ptr__char_ >::default() ;
;
;
  { let __object = &raw mut ( * parse ) ; let _it: *const libc::c_char  = std_formatter_const_void_ptr__char_::parse ( LvalueRef::bind(&raw mut formatter ) , LvalueRef ::bind ( parse ) , ) ; std_basic_format_parse_context_char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
  { let __object = &raw mut ( * context ) ; let _it: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___  = std_formatter_const_void_ptr__char_::format_2_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(&raw const formatter ) , value , LvalueRef ::bind ( context ) , ) ; std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::advance_to ( LvalueRef::bind(__object) , _it , ) }   ;
} }
impl Default for std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_kind : std___format___kind_none , _M_char : (0 as libc::c_char) , _M_signed : 0_i128 , _M_unsigned : 0_u128 , _M_real : 0_f64 , _M_text : <std_basic_string_view_char__std_char_traits_char__ >::default() , _M_pointer : std::ptr::null() , _M_handle : <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle >::default() , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_1(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  0_u64 as usize   ); } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_2_2(this: *mut Self, store: LvalueRef<Const<std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ >>, ) { let store =  store.as_ptr() as *const std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_  ; (&raw mut (*this)._M_args).write(( * store ) . _M_args .as_ptr() ); (&raw mut (*this)._M_size).write(  2_u64 as usize   ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_size : usize , }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn get ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ; return if   ( i ) < ( ( * this ) . _M_size )   {   * ( * this ) . _M_args . offset ( ( i ) as isize )   } else { <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() } ;
} }
impl Default for std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { fn default() -> Self { unsafe { std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { _M_args : std::ptr::null() , _M_size : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits, Copy, Clone, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { _M_args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , _M_out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_locale : *const std_locale , }
impl std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ { pub unsafe fn constructor_1(this: *mut Self, mut args: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ , mut out: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , mut loc: *const std_locale , ) { (&raw mut (*this)._M_args).write(args ); (&raw mut (*this)._M_out).write(out ); (&raw mut (*this)._M_locale).write(loc ); } pub unsafe fn arg ( this: LvalueRef<Const<Self>> , mut id : usize , ) -> std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { let this =  this.as_ptr() as *const std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::get ( LvalueRef::bind(&raw const ( * this ) . _M_args ) , id , ) ;
} pub unsafe fn locale ( this: LvalueRef<Self> , __return: *mut std_locale , ) { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; if ! ( ( ( * this ) . _M_locale ).is_null() ) { std_locale::constructor_2(__return, LvalueRef::bind(& ( * ( * this ) . _M_locale ) )) ;
return ;
;
} std_locale::constructor_1(__return) ;
return ;
;
} pub unsafe fn out ( this: LvalueRef<Self> , ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; return ( * this ) . _M_out ;
} pub unsafe fn advance_to ( this: LvalueRef<Self> , mut it : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ , ) { let this =  this.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ; ( * this ) . _M_out = it ;
} }
pub unsafe fn __unmatched_left_brace_169() {
    __throw_format_error_163(c"format error: unmatched \'{\' in format string".as_ptr());
}
pub unsafe fn __invalid_arg_id_168() {
    __throw_format_error_163(c"format error: invalid arg-id in format string".as_ptr());
}
pub unsafe fn __invalid_spec_170() {
    __throw_format_error_163(c"format error: failed to parse format-spec".as_ptr());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___format___code_point {
    pub value: u32,
    pub size: i32,
}
pub unsafe fn __decode_171(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
) -> std___format___code_point {
    let mut unit: FnPtr<fn(usize) -> u32> = lambda!(
        {
            let text: *mut std_basic_string_view_char__std_char_traits_char__ = &mut text;
        },
        |mut j: usize| -> u32 {
            return if (j)
                < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const (*text),
                ))) {
                ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const (*text)),
                    j,
                ))
                .as_ptr() as *const libc::c_char)) as u8) as u32
            } else {
                0_u32
            };
        }
    );
    let mut first: u32 = unit.call(i);
    {
        let mut size: i32 = if (first) < (194_u32) {
            1
        } else {
            if (first) < (224_u32) {
                2
            } else {
                if (first) < (240_u32) {
                    3
                } else {
                    if (first) < (245_u32) { 4 } else { 1 }
                }
            }
        };
        if (size) == (1) {
            return std___format___code_point {
                value: if (first) < (128_u32) {
                    first
                } else {
                    65533_u32
                },
                size: 1,
            };
        }
        let mut value: u32 = (first) & (((127) >> (size)) as u32);
        {
            let mut j: i32 = 1;
            'loop_: while (j) < (size) {
                'for_body: {
                    let mut next: u32 = unit.call((i).wrapping_add(j as usize));
                    if ((next) & (192_u32)) != (128_u32) {
                        return std___format___code_point {
                            value: 65533_u32,
                            size: j,
                        };
                    }
                    value = ((value) << (6)) | ((next) & (63_u32));
                }
                j.prefix_inc();
            }
        }
        let mut valid: bool = ((size) == (2))
            || (((size) == (3))
                && ((value) >= (2048_u32))
                && (((value) < (55296_u32)) || ((value) > (57343_u32))))
            || (((size) == (4)) && ((value) >= (65536_u32)) && ((value) <= (1114111_u32)));
        return std___format___code_point {
            value: if valid { value } else { 65533_u32 },
            size: size,
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __append_172(out: LvalueRef<Vec<libc::c_char>>, mut c: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    if ((c) < (128_u32)) || ((::std::mem::size_of::<libc::c_char>()) != (1_usize)) {
        {
            let mut __tmp_96 = { c as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_96);
            (*out).push(0)
        };
    } else if (c) < (2048_u32) {
        {
            let mut __tmp_97 = { ((192_u32) | ((c) >> (6))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_97);
            (*out).push(0)
        };
        {
            let mut __tmp_98 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_98);
            (*out).push(0)
        };
    } else if (c) < (65536_u32) {
        {
            let mut __tmp_99 = { ((224_u32) | ((c) >> (12))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_99);
            (*out).push(0)
        };
        {
            let mut __tmp_100 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_100);
            (*out).push(0)
        };
        {
            let mut __tmp_101 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_101);
            (*out).push(0)
        };
    } else {
        {
            let mut __tmp_102 = { ((240_u32) | ((c) >> (18))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_102);
            (*out).push(0)
        };
        {
            let mut __tmp_103 = { ((128_u32) | (((c) >> (12)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_103);
            (*out).push(0)
        };
        {
            let mut __tmp_104 = { ((128_u32) | (((c) >> (6)) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_104);
            (*out).push(0)
        };
        {
            let mut __tmp_105 = { ((128_u32) | ((c) & (63_u32))) as libc::c_char };
            (*out).pop();
            (*out).push(__tmp_105);
            (*out).push(0)
        };
    }
}
pub unsafe fn __is_wide_173(mut c: u32) -> bool {
    return ((c) >= (4352_u32))
        && (((c) <= (4447_u32))
            || (((c) >= (8986_u32)) && ((c) <= (8987_u32)))
            || ((c) == (9001_u32))
            || ((c) == (9002_u32))
            || (((c) >= (9193_u32)) && ((c) <= (9196_u32)))
            || ((c) == (9200_u32))
            || ((c) == (9203_u32))
            || (((c) >= (9725_u32)) && ((c) <= (9726_u32)))
            || (((c) >= (9748_u32)) && ((c) <= (9749_u32)))
            || (((c) >= (9800_u32)) && ((c) <= (9811_u32)))
            || ((c) == (9855_u32))
            || ((c) == (9875_u32))
            || ((c) == (9889_u32))
            || (((c) >= (9898_u32)) && ((c) <= (9899_u32)))
            || (((c) >= (9917_u32)) && ((c) <= (9918_u32)))
            || (((c) >= (9924_u32)) && ((c) <= (9925_u32)))
            || ((c) == (9934_u32))
            || ((c) == (9940_u32))
            || ((c) == (9962_u32))
            || (((c) >= (9970_u32)) && ((c) <= (9971_u32)))
            || ((c) == (9973_u32))
            || ((c) == (9978_u32))
            || ((c) == (9981_u32))
            || ((c) == (9989_u32))
            || (((c) >= (9994_u32)) && ((c) <= (9995_u32)))
            || ((c) == (10024_u32))
            || ((c) == (10060_u32))
            || ((c) == (10062_u32))
            || (((c) >= (10067_u32)) && ((c) <= (10069_u32)))
            || ((c) == (10071_u32))
            || (((c) >= (10133_u32)) && ((c) <= (10135_u32)))
            || ((c) == (10160_u32))
            || ((c) == (10175_u32))
            || (((c) >= (11035_u32)) && ((c) <= (11036_u32)))
            || ((c) == (11088_u32))
            || ((c) == (11093_u32))
            || (((c) >= (11904_u32)) && ((c) <= (12350_u32)))
            || (((c) >= (12353_u32)) && ((c) <= (19903_u32)))
            || (((c) >= (19968_u32)) && ((c) <= (42191_u32)))
            || (((c) >= (43360_u32)) && ((c) <= (43391_u32)))
            || (((c) >= (44032_u32)) && ((c) <= (55203_u32)))
            || (((c) >= (63744_u32)) && ((c) <= (64255_u32)))
            || (((c) >= (65040_u32)) && ((c) <= (65049_u32)))
            || (((c) >= (65072_u32)) && ((c) <= (65135_u32)))
            || (((c) >= (65280_u32)) && ((c) <= (65376_u32)))
            || (((c) >= (65504_u32)) && ((c) <= (65510_u32)))
            || (((c) >= (94176_u32)) && ((c) <= (101631_u32)))
            || (((c) >= (110576_u32)) && ((c) <= (111359_u32)))
            || ((c) == (126980_u32))
            || ((c) == (127183_u32))
            || ((c) == (127374_u32))
            || (((c) >= (127377_u32)) && ((c) <= (127386_u32)))
            || (((c) >= (127488_u32)) && ((c) <= (127776_u32)))
            || (((c) >= (127789_u32)) && ((c) <= (127797_u32)))
            || (((c) >= (127799_u32)) && ((c) <= (127868_u32)))
            || (((c) >= (127870_u32)) && ((c) <= (127891_u32)))
            || (((c) >= (127904_u32)) && ((c) <= (127946_u32)))
            || (((c) >= (127951_u32)) && ((c) <= (127955_u32)))
            || (((c) >= (127968_u32)) && ((c) <= (127984_u32)))
            || ((c) == (127988_u32))
            || (((c) >= (127992_u32)) && ((c) <= (128062_u32)))
            || ((c) == (128064_u32))
            || (((c) >= (128066_u32)) && ((c) <= (128252_u32)))
            || (((c) >= (128255_u32)) && ((c) <= (128317_u32)))
            || (((c) >= (128331_u32)) && ((c) <= (128334_u32)))
            || (((c) >= (128336_u32)) && ((c) <= (128359_u32)))
            || ((c) == (128378_u32))
            || (((c) >= (128405_u32)) && ((c) <= (128406_u32)))
            || ((c) == (128420_u32))
            || (((c) >= (128507_u32)) && ((c) <= (128591_u32)))
            || (((c) >= (128640_u32)) && ((c) <= (128709_u32)))
            || ((c) == (128716_u32))
            || (((c) >= (128720_u32)) && ((c) <= (128722_u32)))
            || (((c) >= (128725_u32)) && ((c) <= (128727_u32)))
            || (((c) >= (128732_u32)) && ((c) <= (128735_u32)))
            || (((c) >= (128747_u32)) && ((c) <= (128748_u32)))
            || (((c) >= (128756_u32)) && ((c) <= (128764_u32)))
            || (((c) >= (128992_u32)) && ((c) <= (129003_u32)))
            || ((c) == (129008_u32))
            || (((c) >= (129292_u32)) && ((c) <= (129338_u32)))
            || (((c) >= (129340_u32)) && ((c) <= (129349_u32)))
            || (((c) >= (129351_u32)) && ((c) <= (129535_u32)))
            || (((c) >= (129648_u32)) && ((c) <= (129791_u32)))
            || (((c) >= (131072_u32)) && ((c) <= (196605_u32)))
            || (((c) >= (196608_u32)) && ((c) <= (262141_u32))));
}
pub unsafe fn __extends_grapheme_174(mut c: u32) -> bool {
    return ((c) >= (768_u32))
        && (((c) <= (879_u32))
            || (((c) >= (1155_u32)) && ((c) <= (1161_u32)))
            || (((c) >= (1425_u32)) && ((c) <= (1469_u32)))
            || ((c) == (1471_u32))
            || ((c) == (1473_u32))
            || ((c) == (1474_u32))
            || ((c) == (1476_u32))
            || ((c) == (1477_u32))
            || ((c) == (1479_u32))
            || (((c) >= (1552_u32)) && ((c) <= (1562_u32)))
            || (((c) >= (1611_u32)) && ((c) <= (1631_u32)))
            || ((c) == (1648_u32))
            || (((c) >= (1750_u32)) && ((c) <= (1756_u32)))
            || (((c) >= (1759_u32)) && ((c) <= (1764_u32)))
            || (((c) >= (2304_u32)) && ((c) <= (2307_u32)))
            || (((c) >= (2362_u32)) && ((c) <= (2364_u32)))
            || (((c) >= (2366_u32)) && ((c) <= (2383_u32)))
            || ((c) == (3633_u32))
            || (((c) >= (3636_u32)) && ((c) <= (3642_u32)))
            || (((c) >= (3655_u32)) && ((c) <= (3662_u32)))
            || (((c) >= (4448_u32)) && ((c) <= (4607_u32)))
            || (((c) >= (6832_u32)) && ((c) <= (6862_u32)))
            || (((c) >= (7616_u32)) && ((c) <= (7679_u32)))
            || ((c) == (8204_u32))
            || ((c) == (8205_u32))
            || (((c) >= (8400_u32)) && ((c) <= (8432_u32)))
            || (((c) >= (12330_u32)) && ((c) <= (12335_u32)))
            || ((c) == (12441_u32))
            || ((c) == (12442_u32))
            || (((c) >= (65024_u32)) && ((c) <= (65039_u32)))
            || (((c) >= (65056_u32)) && ((c) <= (65071_u32)))
            || (((c) >= (127995_u32)) && ((c) <= (127999_u32)))
            || (((c) >= (917536_u32)) && ((c) <= (917631_u32)))
            || (((c) >= (917760_u32)) && ((c) <= (917999_u32))));
}
pub unsafe fn __truncate_175(
    text: LvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    mut limit: usize,
) -> usize {
    let text = text.as_ptr() as *mut std_basic_string_view_char__std_char_traits_char__;
    let mut width: usize = 0_usize;
    let mut i: usize = 0_usize;
    let mut joined: bool = false;
    let mut flag: bool = false;
    'loop_: while (i)
        < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
            &raw const (*text),
        )))
    {
        let mut c: std___format___code_point = __decode_171(*text, i);
        let mut region: bool = ((c.value) >= (127462_u32)) && ((c.value) <= (127487_u32));
        if ((i) == (0_usize))
            || (!((__extends_grapheme_174(c.value)) || (joined) || ((region) && (flag))))
        {
            let mut added: usize = if __is_wide_173(c.value) { 2 } else { 1 } as usize;
            if (added) > ((limit).wrapping_sub(width)) {
                (*text) = std_basic_string_view_char__std_char_traits_char__::substr(
                    LvalueRef::bind(&raw const (*text)),
                    0_usize,
                    i,
                );
                break;
            }
            width = (width).wrapping_add(added);
            flag = region;
        } else {
            flag = false;
        }
        joined = (c.value) == (8205_u32);
        i = (i).wrapping_add(c.size as usize);
    }
    return width;
}
pub unsafe fn __pad_176(out: LvalueRef<Vec<libc::c_char>>, mut n: usize, mut fill: u32) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (n) != (0_usize) {
        'for_body: {
            __append_172(LvalueRef::bind(out), fill);
        }
        n.prefix_dec();
    }
}
pub unsafe fn __int_from_arg_177(
    arg: LvalueRef<Const<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >>,
) -> usize {
    let arg =  arg.as_ptr() as *const std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  ;
    return {
        temporary!(__tmp_106: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            let __object = &raw const (*arg);
            temporary!(__tmp_106 = lambda! ( Generic , { } , | mut value : bool , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0 )   { return   value as usize   ;
} } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u32 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u32 )   { return   value as usize   ;
} } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_i64 )   { return   value as usize   ;
} } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u64 , | -> usize { ;
;
{ { if   ( value ) >= ( 0_u64 )   { return   value as usize   ;
} } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : i128 , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : u128 , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f32 , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : f64 , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const libc::c_char , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_string_view_char__std_char_traits_char__ , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : *const ::libc::c_void , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char____char___handle , | -> usize { ;
;
{ { } } __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } , | mut value : std_monostate , | -> usize { ;
;
{ __invalid_arg_id_168 ( ) ;
} __throw_format_error_163 ( c"format error: argument used for width or precision must be a non-negative integer" .as_ptr() , ) ;
panic!("ub: non-void function does not return a value") } ) );
            std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_visit_4_class__lambda_at_format_1314_23_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_106 ) , )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec {
    pub fill: u32,
    pub align: libc::c_char,
    pub sign: libc::c_char,
    pub alternate: bool,
    pub zero: bool,
    pub localized: bool,
    pub width_is_arg: bool,
    pub has_width: bool,
    pub precision_is_arg: bool,
    pub has_precision: bool,
    pub width: usize,
    pub precision: usize,
    pub type_: libc::c_char,
}
impl std___format___spec {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_107: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).width_is_arg {
                {
                    temporary!(__tmp_107 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . width , ) );
                    __int_from_arg_177(LvalueRef::bind(&mut __tmp_107))
                }
            } else {
                (*this).width
            }
        };
    }
    pub unsafe fn _M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_(
        this: LvalueRef<Const<Self>>,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> usize {
        let this = this.as_ptr() as *const std___format___spec;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            temporary!(__tmp_108: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            if (*this).precision_is_arg {
                {
                    temporary!(__tmp_108 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const ( * context ) ) , ( * this ) . precision , ) );
                    __int_from_arg_177(LvalueRef::bind(&mut __tmp_108))
                }
            } else {
                (*this).precision
            }
        };
    }
}
impl Default for std___format___spec {
    fn default() -> Self {
        unsafe {
            std___format___spec {
                fill: ((' ' as libc::c_char) as u32),
                align: (0 as libc::c_char),
                sign: (0 as libc::c_char),
                alternate: false,
                zero: false,
                localized: false,
                width_is_arg: false,
                has_width: false,
                precision_is_arg: false,
                has_precision: false,
                width: 0_usize,
                precision: 0_usize,
                type_: (0 as libc::c_char),
            }
        }
    }
}
pub unsafe fn __is_digit_178(mut c: libc::c_char) -> bool {
    return ((c as i32) >= (('0' as libc::c_char) as i32))
        && ((c as i32) <= (('9' as libc::c_char) as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___spec_parser_char_ {
    pub context: *mut std_basic_format_parse_context_char_,
    pub first: *const libc::c_char,
    pub last: *const libc::c_char,
    pub spec: std___format___spec,
}
impl std___format___spec_parser_char_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) {
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        (&raw mut (*this).context).write(context);
        (&raw mut (*this).first).write(std_basic_format_parse_context_char_::begin(
            LvalueRef::bind(&raw const (*context)),
        ));
        (&raw mut (*this).last).write(std_basic_format_parse_context_char_::end(LvalueRef::bind(
            &raw const (*context),
        )));
        (&raw mut (*this).spec).write(<std___format___spec>::default());
    }
    pub unsafe fn done(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___format___spec_parser_char_;
        return (((*this).first) == ((*this).last))
            || (((*(*this).first) as i32) == (('}' as libc::c_char) as i32));
    }
    pub unsafe fn to_align(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) == (('<' as libc::c_char) as i32))
            || ((c as i32) == (('>' as libc::c_char) as i32))
            || ((c as i32) == (('^' as libc::c_char) as i32))
        {
            c as libc::c_char
        } else {
            '\0' as libc::c_char
        };
    }
    pub unsafe fn fill_and_align(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) == (('{' as libc::c_char) as i32))
        {
            return;
        }
        object!(
            text,
            std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                (*this).first,
                (*this).last
            )
        );
        let mut c: std___format___code_point = __decode_171(text, 0_usize);
        let mut size: usize = c.size as usize;
        if ((size)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            ))))
            && (std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            ) != 0)
        {
            (*this).spec.fill = c.value;
            (*this).spec.align = std___format___spec_parser_char_::to_align(
                *((std_basic_string_view_char__std_char_traits_char__::operator_index(
                    LvalueRef::bind(&raw const text),
                    size,
                ))
                .as_ptr() as *const libc::c_char),
            );
            (*this).first = ((*this).first).wrapping_add((size).wrapping_add(1_usize) as usize);
        } else if std___format___spec_parser_char_::to_align(*(*this).first) != 0 {
            (*this).spec.align = std___format___spec_parser_char_::to_align(*(*this).first);
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn sign(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (!(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))))
            && ((((*(*this).first) as i32) == (('+' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == (('-' as libc::c_char) as i32))
                || (((*(*this).first) as i32) == ((' ' as libc::c_char) as i32)))
        {
            (*this).spec.sign = (*(*this).first) as libc::c_char;
            (*this).first.prefix_inc();
        }
    }
    pub unsafe fn flag(this: LvalueRef<Self>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if (std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())))
            || (((*(*this).first) as i32) != (c as i32))
        {
            return false;
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn integer(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut value: usize = 0_usize;
        'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_178(*(*this).first)) {
            'for_body: {
                value = ((value).wrapping_mul(10_usize)).wrapping_add(
                    (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                );
                if (value) > (65535_usize) {
                    __throw_format_error_163(
                        c"format error: invalid width or precision in format-spec".as_ptr(),
                    );
                }
            }
            (*this).first.prefix_inc();
        }
        return value;
    }
    pub unsafe fn width_or_precision(
        this: LvalueRef<Self>,
        value: LvalueRef<usize>,
        is_arg: LvalueRef<bool>,
    ) -> bool {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let value = value.as_ptr() as *mut usize;
        let is_arg = is_arg.as_ptr() as *mut bool;
        if ((*this).first) == ((*this).last) {
            return false;
        }
        if __is_digit_178(*(*this).first) {
            (*value) = std___format___spec_parser_char_::integer(LvalueRef::bind(this));
            return true;
        }
        if ((*(*this).first) as i32) != (('{' as libc::c_char) as i32) {
            return false;
        }
        (*is_arg) = true;
        (*this).first.prefix_inc();
        if ((*this).first) == ((*this).last) {
            __unmatched_left_brace_169();
        }
        if ((*(*this).first) as i32) == (('}' as libc::c_char) as i32) {
            (*value) = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(
                &raw mut (*(*this).context),
            ));
        } else {
            (*value) = std___format___spec_parser_char_::arg_id(LvalueRef::bind(this));
            if (((*this).first) == ((*this).last))
                || (((*(*this).first) as i32) != (('}' as libc::c_char) as i32))
            {
                __invalid_arg_id_168();
            }
        }
        (*this).first.prefix_inc();
        return true;
    }
    pub unsafe fn arg_id(this: LvalueRef<Self>) -> usize {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        let mut id: usize = 0_usize;
        if (((*this).first) == ((*this).last)) || (!(__is_digit_178(*(*this).first))) {
            __invalid_arg_id_168();
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            (*this).first.prefix_inc();
        } else {
            'loop_: while (((*this).first) != ((*this).last)) && (__is_digit_178(*(*this).first)) {
                'for_body: {
                    id = ((id).wrapping_mul(10_usize)).wrapping_add(
                        (((*(*this).first) as i32) - (('0' as libc::c_char) as i32)) as usize,
                    );
                    if (id) > (65535_usize) {
                        __invalid_arg_id_168();
                    }
                }
                (*this).first.prefix_inc();
            }
        }
        std_basic_format_parse_context_char_::check_arg_id(
            LvalueRef::bind(&raw mut (*(*this).context)),
            id,
        );
        return id;
    }
    pub unsafe fn width(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        if ((*(*this).first) as i32) == (('0' as libc::c_char) as i32) {
            __throw_format_error_163(
                c"format error: width must be non-zero in format string".as_ptr(),
            );
        }
        (*this).spec.has_width = {
            let _value: *mut usize = &mut (*this).spec.width;
            let _is_arg: *mut bool = &mut (*this).spec.width_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        };
    }
    pub unsafe fn precision(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if !(std___format___spec_parser_char_::flag(LvalueRef::bind(this), '.' as libc::c_char)) {
            return;
        }
        if !({
            let _value: *mut usize = &mut (*this).spec.precision;
            let _is_arg: *mut bool = &mut (*this).spec.precision_is_arg;
            std___format___spec_parser_char_::width_or_precision(
                LvalueRef::bind(this),
                LvalueRef::bind(_value),
                LvalueRef::bind(_is_arg),
            )
        }) {
            __throw_format_error_163(
                c"format error: missing precision after \'.\' in format string".as_ptr(),
            );
        }
        (*this).spec.has_precision = true;
    }
    pub unsafe fn type_(this: LvalueRef<Self>, mut types: *const libc::c_char) {
        let this = this.as_ptr() as *mut std___format___spec_parser_char_;
        if std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const())) {
            return;
        }
        'loop_: while ((*types) as i32) != (('\0' as libc::c_char) as i32) {
            'for_body: {
                if ((*(*this).first) as i32) == ((*types) as i32) {
                    (*this).spec.type_ = *types;
                    (*this).first.prefix_inc();
                    break 'loop_;
                }
            }
            types.prefix_inc();
        }
        if !(std___format___spec_parser_char_::done(LvalueRef::bind((this).cast_const()))) {
            __invalid_spec_170();
        }
    }
}
pub unsafe fn __write_padded_179(
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut text_width: usize,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
    mut align: libc::c_char,
    mut fill: u32,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
    let mut out : std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::out ( LvalueRef::bind(&raw mut ( * context ) ) , ) ;
    if (width) <= (text_width) {
        {
            let mut __begin0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const text,
                ));
            let mut __end0: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const text,
                ));
            'loop_: for _ in Iterator::new(
                (&mut __begin0).bind_lvalue(),
                (&mut __end0).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char = *__begin0;
                {
                    temporary!(__tmp_109: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                    std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_109 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
                };
            }
        }
        return out;
    }
    let mut padding: usize = (width).wrapping_sub(text_width);
    let mut before: usize = if (align as i32) == (('>' as libc::c_char) as i32) {
        padding
    } else {
        if (align as i32) == (('^' as libc::c_char) as i32) {
            (padding).wrapping_div(2_usize)
        } else {
            0_usize
        }
    };
    let mut padded: Vec<libc::c_char> = vec![0];
    let _dtor_padded = DestroyGuard::new(&raw mut padded);
    __pad_176(LvalueRef::bind(&mut padded), before, fill);
    basic_string_append_180(LvalueRef::bind(&mut padded), LvalueRef::bind(&text));
    __pad_176(
        LvalueRef::bind(&mut padded),
        (padding).wrapping_sub(before),
        fill,
    );
    {
        let mut __begin0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr());
        let mut __end0: RandomAccessIterator<libc::c_char> =
            RandomAccessIterator::Vec((padded).as_mut_ptr().add((padded).len() - 1));
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let mut c: libc::c_char =
                *((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char);
            {
                temporary!(__tmp_110: std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ = ZeroInitialization::zero_init());
                std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_110 = std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut out ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ ) ) ) , LvalueRef ::bind ( & c ) , )
            };
        }
    }
    return out;
}
pub unsafe fn __localize_181(
    __return: *mut Vec<libc::c_char>,
    number: LvalueRef<Const<Vec<libc::c_char>>>,
    mut prefix: usize,
    loc: LvalueRef<Const<std_locale>>,
) {
    let number = number.as_ptr() as *const Vec<libc::c_char>;
    let loc = loc.as_ptr() as *const std_locale;
    let punct: *const std_numpunct_char_ =
        (use_facet_38(LvalueRef::bind(loc))).as_ptr() as *const std_numpunct_char_;
    let mut end: usize = prefix;
    'loop_: while ((end) < ((*number).len() - 1))
        && (((&(*number))[end] as i32) != ((('.' as libc::c_char) as libc::c_char) as i32))
        && (((&(*number))[end] as i32) != ((('+' as libc::c_char) as libc::c_char) as i32))
        && (((&(*number))[end] as i32) != ((('-' as libc::c_char) as libc::c_char) as i32))
    {
        end.prefix_inc();
    }
    let has_sign: bool = ((end) < ((*number).len() - 1))
        && (((&(*number))[end] as i32) != ((('.' as libc::c_char) as libc::c_char) as i32));
    if has_sign {
        end.prefix_dec();
    }
    let mut text: Vec<libc::c_char> = {
        let __range =
            (0_usize)..::std::cmp::min((0_usize).saturating_add(prefix), (*number).len() - 1);
        let mut __tmp1 = (&(*number))[__range].to_vec();
        __tmp1.push(0);
        __tmp1
    };
    let _dtor_text = DestroyGuard::new(&raw mut text);
    {
        temporary!(__tmp_112: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_114: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_113: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_111: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (text).append_chars(
                (*temporary!(__tmp_111, {
                    temporary!(
                        __tmp_112 = {
                            let __range = (prefix)
                                ..::std::cmp::min(
                                    (prefix).saturating_add((end).wrapping_sub(prefix)),
                                    (*number).len() - 1,
                                );
                            let mut __tmp1 = (&(*number))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    let _separator: libc::c_char =
                        std_numpunct_char_::thousands_sep(LvalueRef::bind(&raw const (*punct)));
                    temporary!(
                        __tmp_113,
                        __cpp2rust_grouping_121(
                            &raw mut __tmp_113,
                            (*temporary!(
                                __tmp_114,
                                std_numpunct_char_::grouping(
                                    LvalueRef::bind(&raw const (*punct)),
                                    &raw mut __tmp_114,
                                )
                            ))
                            .as_ptr(),
                        )
                    );
                    __cpp2rust_group_122(
                        &raw mut __tmp_111,
                        LvalueRef::bind(&mut __tmp_112),
                        _separator,
                        LvalueRef::bind(&mut __tmp_113),
                    )
                }))
                .chars(),
            );
        }
    };
    if ((end) < ((*number).len() - 1)) && (!(has_sign)) {
        {
            let mut __tmp_115 =
                { std_numpunct_char_::decimal_point(LvalueRef::bind(&raw const (*punct))) };
            (text).pop();
            (text).push(__tmp_115);
            (text).push(0)
        };
        end.prefix_inc();
    }
    basic_string_append_182(
        LvalueRef::bind(&mut text),
        LvalueRef::bind(number),
        end,
        usize::MAX,
    );
    __return.write(std::mem::replace(&mut text, vec![0]));
    return;
}
pub unsafe fn __write_number_167(
    mut number: std_basic_string_view_char__std_char_traits_char__,
    mut prefix: usize,
    mut pads_with_zeros: bool,
    context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    spec: LvalueRef<Const<std___format___spec>>,
) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
    let spec = spec.as_ptr() as *const std___format___spec;
    object!(text, Vec<libc::c_char>, |text| {
        temporary!(__tmp_116: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let _first: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::begin(LvalueRef::bind(
                    &raw const number,
                ));
            let _last: *const libc::c_char =
                std_basic_string_view_char__std_char_traits_char__::end(LvalueRef::bind(
                    &raw const number,
                ));
            temporary!(__tmp_116 = CxxAllocator::zero_init());
            basic_string_construct_165(text, _first, _last, LvalueRef::bind(&mut __tmp_116))
        }
    });
    if ((*spec).localized) && (pads_with_zeros) {
        {
            temporary!(__tmp_118: std_locale = ZeroInitialization::zero_init());
            temporary!(__tmp_117: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                text = std::mem::replace(
                    &mut (*(temporary!(__tmp_117, {
                        temporary!(__tmp_118, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::locale ( LvalueRef::bind(&raw mut ( * context ) ) , &raw mut __tmp_118 , ) );
                        __localize_181(
                            &raw mut __tmp_117,
                            LvalueRef::bind(&text),
                            prefix,
                            LvalueRef::bind(&mut __tmp_118),
                        )
                    }))),
                    vec![0],
                );
            }
        };
    }
    if (!((*spec).align != 0)) && ((*spec).zero) && (pads_with_zeros) {
        let mut width : usize = std___format___spec::_M_get_width_1_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * spec ) ) , LvalueRef ::bind ( context ) , ) ;
        if (width) > ((text).len() - 1) {
            {
                let _self_: *mut Vec<libc::c_char> = &mut text;
                let _n: usize = (width).wrapping_sub((text).len() - 1);
                basic_string_insert_183(
                    LvalueRef::bind(_self_),
                    prefix,
                    _n,
                    ('0' as libc::c_char) as libc::c_char,
                )
            };
        }
    }
    return {
        let _text: std_basic_string_view_char__std_char_traits_char__ =
            basic_string_convert_164(LvalueRef::bind(&text));
        let _text_width: usize = (text).len() - 1;
        let _spec: *const std___format___spec = spec;
        let _align: libc::c_char = if (*spec).align != 0 {
            (*spec).align
        } else {
            '>' as libc::c_char
        };
        let _fill: u32 = if (*spec).align != 0 {
            (*spec).fill
        } else {
            32 as u32
        };
        __write_padded_179(
            _text,
            _text_width,
            LvalueRef::bind(context),
            LvalueRef::bind(_spec),
            _align,
            _fill,
        )
    };
}
pub unsafe fn __append_escaped_184(
    out: LvalueRef<Vec<libc::c_char>>,
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut i: usize,
    mut c: std___format___code_point,
    mut quote: libc::c_char,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    let mut escape: FnPtr<fn(libc::c_char)> = lambda!(
        {
            let out: *mut Vec<libc::c_char> = out;
        },
        |mut letter: libc::c_char| {
            {
                (*out).pop();
                (*out).push(('\\' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
            {
                let mut __tmp_119 = { letter as libc::c_char };
                (*out).pop();
                (*out).push(__tmp_119);
                (*out).push(0)
            };
        }
    );
    let mut number: FnPtr<fn(libc::c_char, u32)> = lambda!(
        {
            let escape: *mut FnPtr<fn(libc::c_char)> = &mut escape;
            let out: *mut Vec<libc::c_char> = out;
        },
        |mut letter: libc::c_char, mut value: u32| {
            (*escape).call(letter);
            {
                (*out).pop();
                (*out).push(('{' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
            let mut digits: [libc::c_char; 8] = [0 as libc::c_char; 8];
            let mut end: *mut libc::c_char = ({
                let _first: *mut libc::c_char = digits.as_mut_ptr();
                let _last: *mut libc::c_char = digits.as_mut_ptr().offset((8) as isize);
                to_chars_131(_first, _last, value, 16)
            })
            .ptr;
            {
                let mut p: *const libc::c_char = (digits.as_mut_ptr()).cast_const();
                'loop_: while (p) != ((end).cast_const()) {
                    'for_body: {
                        {
                            let mut __tmp_120 = { (*p) as libc::c_char };
                            (*out).pop();
                            (*out).push(__tmp_120);
                            (*out).push(0)
                        };
                    }
                    p.prefix_inc();
                }
            }
            {
                (*out).pop();
                (*out).push(('}' as libc::c_char) as libc::c_char);
                (*out).push(0)
            };
        }
    );
    if (c.value) == (('\t' as libc::c_char) as u32) {
        escape.call('t' as libc::c_char);
    } else if (c.value) == (('\n' as libc::c_char) as u32) {
        escape.call('n' as libc::c_char);
    } else if (c.value) == (('\r' as libc::c_char) as u32) {
        escape.call('r' as libc::c_char);
    } else if ((c.value) == (('\\' as libc::c_char) as u32)) || ((c.value) == (quote as u32)) {
        escape.call(c.value as libc::c_char);
    } else if ((c.value) == (65533_u32))
        && (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            != ((-17 as libc::c_char) as i32))
        && (((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
            LvalueRef::bind(&raw const text),
            i,
        ))
        .as_ptr() as *const libc::c_char)) as i32)
            != ((-3 as libc::c_char) as i32))
    {
        {
            let mut j: i32 = 0;
            'loop_: while (j) < (c.size) {
                'for_body: {
                    number.call(
                        'x' as libc::c_char,
                        ((*((std_basic_string_view_char__std_char_traits_char__::operator_index(
                            LvalueRef::bind(&raw const text),
                            (i).wrapping_add(j as usize),
                        ))
                        .as_ptr() as *const libc::c_char)) as u8) as u32,
                    );
                }
                j.prefix_inc();
            }
        }
    } else if ((c.value) < (32_u32))
        || (((c.value) >= (127_u32)) && ((c.value) <= (160_u32)))
        || ((c.value) == (173_u32))
        || (((c.value) >= (8192_u32)) && ((c.value) <= (8207_u32)))
        || (((c.value) >= (8232_u32)) && ((c.value) <= (8239_u32)))
        || (((c.value) >= (8287_u32)) && ((c.value) <= (8303_u32)))
        || ((c.value) == (12288_u32))
        || ((c.value) == (65279_u32))
        || (((c.value) >= (55296_u32)) && ((c.value) <= (63743_u32)))
        || (((i) == (0_usize)) && (__extends_grapheme_174(c.value)))
    {
        number.call('u' as libc::c_char, c.value);
    } else {
        __append_172(LvalueRef::bind(out), c.value);
    }
}
pub unsafe fn __escape_185(
    __return: *mut Vec<libc::c_char>,
    mut text: std_basic_string_view_char__std_char_traits_char__,
    mut quote: libc::c_char,
) {
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    {
        (out).pop();
        (out).push(quote as libc::c_char);
        (out).push(0)
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i)
            < (std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const text,
            )))
        {
            let mut c: std___format___code_point = __decode_171(text, i);
            __append_escaped_184(LvalueRef::bind(&mut out), text, i, c, quote);
            i = (i).wrapping_add(c.size as usize);
        }
    }
    {
        (out).pop();
        (out).push(quote as libc::c_char);
        (out).push(0)
    };
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___string_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___string_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___string_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::type_(LvalueRef::bind(&raw mut parser), c"s?".as_ptr());
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn format_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_185(
                escaped,
                text,
                '\"' as libc::c_char,
            ));
            return std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_164 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___string_formatter_char_::_M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , text , LvalueRef ::bind ( context ) , ) ;
    }
    unsafe fn _M_format_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___string_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut width: usize = 0_usize;
        if ((*this)._M_spec.has_width) || ((*this)._M_spec.has_precision) {
            width = __truncate_175(
                LvalueRef::bind(&mut text),
                if (*this)._M_spec.has_precision {
                    std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
                } else {
                    -1_i32 as usize
                },
            );
        }
        return {
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_179(
                text,
                width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
}
impl Default for std___format___string_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___string_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub unsafe fn __write_digits_166(
    mut end: *mut libc::c_char,
    mut value: u128,
    mut base: u32,
    mut upper: bool,
) -> *mut libc::c_char {
    let mut digit: FnPtr<fn(u32) -> libc::c_char> = lambda!(
        {
            let upper: *mut bool = &mut upper;
        },
        |mut n: u32| -> libc::c_char {
            return if (n) < (10_u32) {
                (('0' as libc::c_char) as u32).wrapping_add(n)
            } else {
                (((if *upper {
                    'A' as libc::c_char
                } else {
                    'a' as libc::c_char
                }) as u32)
                    .wrapping_add(n))
                .wrapping_sub(10_u32)
            } as libc::c_char;
        }
    );
    'loop_: while (value) > ((<u64>::MAX) as u128) {
        (*(*end.prefix_dec())) = digit.call(((value).wrapping_rem(base as u128)) as u32);
        value = (value).wrapping_div(base as u128);
    }
    let mut rest: u64 = value as u64;
    let mut __do_while = true;
    'loop_: while __do_while || ((rest) != (0_u64)) {
        __do_while = false;
        (*(*end.prefix_dec())) = digit.call(((rest).wrapping_rem(base as u64)) as u32);
        rest = (rest).wrapping_div(base as u64);
    }
    return end;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___s__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___s__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___s__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('s' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 's' as libc::c_char;
        }
        if ((('s' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('s' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_163(
                if (('s' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_179(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_185(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_164 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___s__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_163(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___s__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_166(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_167(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned_int_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___s__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u32);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___s__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___s__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___s__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___c__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___c__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___c__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('c' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'c' as libc::c_char;
        }
        if ((('c' as libc::c_char) as i32) != (('d' as libc::c_char) as i32))
            && ((((*this)._M_spec.type_ as i32) == (('c' as libc::c_char) as i32))
                || (((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32)))
            && (((*this)._M_spec.sign != 0)
                || ((*this)._M_spec.alternate)
                || ((*this)._M_spec.zero))
        {
            __throw_format_error_163(
                if (('c' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                    c"format error: format-spec contains invalid formatting options for \'bool\'"
                        .as_ptr()
                } else {
                    c"format error: format-spec contains invalid formatting options for \'charT\'"
                        .as_ptr()
                },
            );
        }
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_179(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_185(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_164 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___c__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_163(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___c__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_166(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_167(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned_char_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u8,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___c__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value as i32) < (0);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___c__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___c__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___c__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___integer_formatter_char___d__ {
    pub _M_spec: std___format___spec,
}
impl std___format___integer_formatter_char___d__ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___integer_formatter_char___d__;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            if (('d' as libc::c_char) as i32) == (('s' as libc::c_char) as i32) {
                c"bBdoxXs".as_ptr()
            } else {
                if (('d' as libc::c_char) as i32) == (('c' as libc::c_char) as i32) {
                    c"bBcdoxX?".as_ptr()
                } else {
                    c"bBcdoxX".as_ptr()
                }
            },
        );
        (*this)._M_spec = parser.spec;
        if ((*this)._M_spec.type_ as i32) == (0) {
            (*this)._M_spec.type_ = 'd' as libc::c_char;
        }
        {}
        return parser.first;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut text: std_basic_string_view_char__std_char_traits_char__,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        return {
            let _text: std_basic_string_view_char__std_char_traits_char__ = text;
            let _text_width: usize = std_basic_string_view_char__std_char_traits_char__::size(
                LvalueRef::bind(&raw const text),
            );
            let _spec: *const std___format___spec = &(*this)._M_spec;
            let _align: libc::c_char = if (*this)._M_spec.align != 0 {
                (*this)._M_spec.align
            } else {
                '<' as libc::c_char
            };
            let _fill: u32 = (*this)._M_spec.fill;
            __write_padded_179(
                _text,
                _text_width,
                LvalueRef::bind(context),
                LvalueRef::bind(_spec),
                _align,
                _fill,
            )
        };
    }
    pub unsafe fn _M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        if ((*this)._M_spec.type_ as i32) == (('?' as libc::c_char) as i32) {
            object!(escaped, Vec<libc::c_char>, |escaped| __escape_185(
                escaped,
                {
                    let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_basic_string_view_char__std_char_traits_char__::constructor_3(
                        &raw mut __v,
                        (&raw mut c as *mut libc::c_char).cast_const(),
                        1_usize,
                    );
                    __v
                },
                '\'' as libc::c_char,
            ));
            return std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , basic_string_convert_164 ( LvalueRef ::bind ( & escaped ) , ) , LvalueRef ::bind ( context ) , ) ;
        }
        return std___format___integer_formatter_char___d__::_M_format_text_3_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , { let mut __v: std_basic_string_view_char__std_char_traits_char__  = ZeroInitialization::zero_init(); std_basic_string_view_char__std_char_traits_char__::constructor_3(&raw mut __v, (   &raw mut c as *mut libc::c_char   ) .cast_const() , 1_usize ) ;
__v } , LvalueRef ::bind ( context ) , ) ;
    }
    pub unsafe fn _M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut negative: bool,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut type_: libc::c_char = (*this)._M_spec.type_;
        if (type_ as i32) == (('c' as libc::c_char) as i32) {
            let mut limit: u128 = (<libc::c_char>::MAX) as u128;
            if if negative {
                (!(true)) || ((value) > ((limit).wrapping_add(1_u128)))
            } else {
                (value) > (limit)
            } {
                __throw_format_error_163(
                    c"format error: integer not representable as character".as_ptr(),
                );
            }
            let mut c: libc::c_char = value as libc::c_char;
            return std___format___integer_formatter_char___d__::_M_format_char_4_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , if negative {   - ( c as i32 ) as libc::c_char   } else { c } , LvalueRef ::bind ( context ) , ) ;
        }
        let mut buffer: [libc::c_char; 131] = [0 as libc::c_char; 131];
        let mut end: *mut libc::c_char = buffer
            .as_mut_ptr()
            .offset((::std::mem::size_of::<[libc::c_char; 131]>()) as isize);
        let mut base: u32 = if ((type_ as i32) == (('b' as libc::c_char) as i32))
            || ((type_ as i32) == (('B' as libc::c_char) as i32))
        {
            2
        } else {
            if (type_ as i32) == (('o' as libc::c_char) as i32) {
                8
            } else {
                if ((type_ as i32) == (('x' as libc::c_char) as i32))
                    || ((type_ as i32) == (('X' as libc::c_char) as i32))
                {
                    16
                } else {
                    10
                }
            }
        } as u32;
        let mut digits: *mut libc::c_char = __write_digits_166(
            end,
            value,
            base,
            (type_ as i32) == (('X' as libc::c_char) as i32),
        );
        let mut begin: *mut libc::c_char = digits;
        if ((*this)._M_spec.alternate)
            && ((base) != (10_u32))
            && (!(((base) == (8_u32)) && ((value) == (0_u128))))
        {
            if (base) != (8_u32) {
                (*(*begin.prefix_dec())) = type_;
            }
            (*(*begin.prefix_dec())) = '0' as libc::c_char;
        }
        if negative {
            (*(*begin.prefix_dec())) = '-' as libc::c_char;
        } else if (((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
            || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32))
        {
            (*(*begin.prefix_dec())) = (*this)._M_spec.sign;
        }
        return {
            let _number: std_basic_string_view_char__std_char_traits_char__ = {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_3(
                    &raw mut __v,
                    (begin).cast_const(),
                    (((end as usize).wrapping_sub(begin as usize).cast_signed()
                        / ::std::mem::size_of::<libc::c_char>().cast_signed())
                        as i64) as usize,
                );
                __v
            };
            let _prefix: usize = (((digits as usize).wrapping_sub(begin as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed())
                as i64) as usize;
            __write_number_167(
                _number,
                _prefix,
                true,
                LvalueRef::bind(context),
                LvalueRef::bind(&(*this)._M_spec),
            )
        };
    }
    pub unsafe fn _M_format_value_6___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: i128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_i128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
    pub unsafe fn _M_format_value_6_unsigned___int128_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: u128,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___integer_formatter_char___d__;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut magnitude: u128 = value as u128;
        let mut negative: bool = (value) < (0_u128);
        return {
            let _negative: bool = negative;
            let _value: u128 = if negative {
                (0_u128).wrapping_sub(magnitude)
            } else {
                magnitude
            };
            std___format___integer_formatter_char___d__::_M_format_integer_5_class_std_back_insert_iterator_class_std_basic_string_char___ ( LvalueRef::bind(this ) , _negative , _value , LvalueRef ::bind ( context ) , )
        };
    }
}
impl Default for std___format___integer_formatter_char___d__ {
    fn default() -> Self {
        unsafe {
            std___format___integer_formatter_char___d__ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___float_formatter_char_ {
    _M_spec: std___format___spec,
}
impl std___format___float_formatter_char_ {
    pub unsafe fn parse(
        this: LvalueRef<Self>,
        context: LvalueRef<std_basic_format_parse_context_char_>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *mut std___format___float_formatter_char_;
        let context = context.as_ptr() as *mut std_basic_format_parse_context_char_;
        object!(
            parser,
            std___format___spec_parser_char_::constructor_1(LvalueRef::bind(context))
        );
        std___format___spec_parser_char_::fill_and_align(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::sign(LvalueRef::bind(&raw mut parser));
        parser.spec.alternate = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '#' as libc::c_char,
        );
        parser.spec.zero = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            '0' as libc::c_char,
        );
        std___format___spec_parser_char_::width(LvalueRef::bind(&raw mut parser));
        std___format___spec_parser_char_::precision(LvalueRef::bind(&raw mut parser));
        parser.spec.localized = std___format___spec_parser_char_::flag(
            LvalueRef::bind(&raw mut parser),
            'L' as libc::c_char,
        );
        std___format___spec_parser_char_::type_(
            LvalueRef::bind(&raw mut parser),
            c"aAeEfFgG".as_ptr(),
        );
        (*this)._M_spec = parser.spec;
        return parser.first;
    }
    unsafe fn _M_type(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        return if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            ((((*this)._M_spec.type_ as i32) - (('A' as libc::c_char) as i32))
                + (('a' as libc::c_char) as i32)) as libc::c_char
        } else {
            (*this)._M_spec.type_
        };
    }
    unsafe fn _M_complete(
        this: LvalueRef<Const<Self>>,
        text: LvalueRef<Vec<libc::c_char>>,
        mut prefix: usize,
        mut precision: usize,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let text = text.as_ptr() as *mut Vec<libc::c_char>;
        let mut exponent: usize = {
            let mut __tmp_121 = {
                if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                    == (('a' as libc::c_char) as i32)
                {
                    'p' as libc::c_char
                } else {
                    'e' as libc::c_char
                }
            };
            (*text).find_chars(&[__tmp_121], 0_usize)
        };
        if (exponent) == (usize::MAX) {
            exponent = {
                let mut __tmp_122 = {
                    if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
                        == (('a' as libc::c_char) as i32)
                    {
                        'P' as libc::c_char
                    } else {
                        'E' as libc::c_char
                    }
                };
                (*text).find_chars(&[__tmp_122], 0_usize)
            };
        }
        if (exponent) == (usize::MAX) {
            exponent = (*text).len() - 1;
        }
        let mut digits: usize = 0_usize;
        let mut significant: bool = false;
        let mut point: bool = false;
        {
            let mut i: usize = prefix;
            'loop_: while (i) < (exponent) {
                'for_body: {
                    if ((&mut (*text))[i] as i32) == (('.' as libc::c_char) as i32) {
                        point = true;
                    } else {
                        significant = (significant)
                            || (((&mut (*text))[i] as i32) != (('0' as libc::c_char) as i32));
                        digits = (digits).wrapping_add(significant as usize);
                    }
                }
                i.prefix_inc();
            }
        }
        if !(significant) {
            digits = 1_usize;
        }
        let mut added: Vec<libc::c_char> = vec![0];
        let _dtor_added = DestroyGuard::new(&raw mut added);
        if !(point) {
            {
                (added).pop();
                (added).push('.' as libc::c_char);
                (added).push(0)
            };
        }
        if (std___format___float_formatter_char_::_M_type(LvalueRef::bind(this)) as i32)
            == (('g' as libc::c_char) as i32)
        {
            'loop_: while (digits) < (precision) {
                'for_body: {
                    {
                        (added).pop();
                        (added).push('0' as libc::c_char);
                        (added).push(0)
                    };
                }
                digits.prefix_inc();
            }
        }
        {
            (*text).insert_chars(exponent, (added).chars());
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn _M_format_value_2_float_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f32,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_float(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_124: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_123: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_123,
                            Constructor::construct(
                                &raw mut __tmp_123,
                                ((temporary!(
                                    __tmp_124 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_123),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_167(
            basic_string_convert_164(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_126: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_125: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_125,
                            Constructor::construct(
                                &raw mut __tmp_125,
                                ((temporary!(
                                    __tmp_126 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_125),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_167(
            basic_string_convert_164(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    pub unsafe fn _M_format_value_2_long_double_class_std_back_insert_iterator_class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        mut value: f64,
        context: LvalueRef<std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_ >,
    ) -> std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let context =  context.as_ptr() as *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  ;
        let mut precision: usize = if (*this)._M_spec.has_precision {
            std___format___spec::_M_get_precision_2_class_std_basic_format_context_class_std_back_insert_iterator_class_std_basic_string_char_____char_ ( LvalueRef::bind(&raw const ( * this ) . _M_spec ) , LvalueRef ::bind ( context ) , )
        } else {
            6_usize
        };
        object!(text, Vec<libc::c_char>, |text| {
            std___format___float_formatter_char_::_M_convert_4_long_double(
                LvalueRef::bind(this),
                text,
                value,
                precision as i32,
            )
        });
        if (((*this)._M_spec.type_ as i32) >= (('A' as libc::c_char) as i32))
            && (((*this)._M_spec.type_ as i32) <= (('G' as libc::c_char) as i32))
        {
            {
                let mut __begin4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr());
                let mut __end4: RandomAccessIterator<libc::c_char> =
                    RandomAccessIterator::Vec((text).as_mut_ptr().add((text).len() - 1));
                'loop_: for _ in Iterator::new(
                    (&mut __begin4).bind_lvalue(),
                    (&mut __end4).bind_lvalue_const(),
                ) {
                    let c: *mut libc::c_char =
                        &mut (*((Indirection::indirection((&mut __begin4).bind_lvalue_const()))
                            .as_ptr() as *mut libc::c_char));
                    if (((*c) as i32) >= (('a' as libc::c_char) as i32))
                        && (((*c) as i32) <= (('z' as libc::c_char) as i32))
                    {
                        (*c) = ((((*c) as i32) - (('a' as libc::c_char) as i32))
                            + (('A' as libc::c_char) as i32))
                            as libc::c_char;
                    }
                }
            }
        }
        if (!((value).is_sign_negative()))
            && ((((*this)._M_spec.sign as i32) == (('+' as libc::c_char) as i32))
                || (((*this)._M_spec.sign as i32) == ((' ' as libc::c_char) as i32)))
        {
            {
                temporary!(__tmp_128: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_127: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    let mut __v: RandomAccessIterator<libc::c_char> =
                        ZeroInitialization::zero_init();
                    {
                        let _self_: *mut Vec<libc::c_char> = &mut text;
                        temporary!(
                            __tmp_127,
                            Constructor::construct(
                                &raw mut __tmp_127,
                                ((temporary!(
                                    __tmp_128 = RandomAccessIterator::Vec((text).as_mut_ptr())
                                ))
                                .bind_lvalue_const(),)
                            )
                        );
                        basic_string_insert_127(
                            &raw mut __v,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_127),
                            (*this)._M_spec.sign,
                        )
                    };
                }
            };
        }
        let mut prefix: usize = ((!((text).len() <= 1))
            && (((text[0_usize] as i32) == (('-' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == (('+' as libc::c_char) as i32))
                || ((text[0_usize] as i32) == ((' ' as libc::c_char) as i32))))
            as usize;
        if ((*this)._M_spec.alternate) && ((value).is_finite()) {
            std___format___float_formatter_char_::_M_complete(
                LvalueRef::bind(this),
                LvalueRef::bind(&mut text),
                prefix,
                precision,
            );
        }
        return __write_number_167(
            basic_string_convert_164(LvalueRef::bind(&text)),
            prefix,
            (value).is_finite(),
            LvalueRef::bind(context),
            LvalueRef::bind(&(*this)._M_spec),
        );
    }
    unsafe fn _M_convert_4_float(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f32,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_156(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_155(begin, end, value, format)
                        } else {
                            to_chars_154(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_159(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_158(begin, end, value, format)
                        } else {
                            to_chars_157(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _M_convert_4_long_double(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut value: f64,
        mut precision: i32,
    ) {
        let this = this.as_ptr() as *const std___format___float_formatter_char_;
        let mut type_: libc::c_char =
            std___format___float_formatter_char_::_M_type(LvalueRef::bind(this));
        let mut format: std_chars_format = if (type_ as i32) == (('a' as libc::c_char) as i32) {
            std_chars_format_hex
        } else {
            if (type_ as i32) == (('e' as libc::c_char) as i32) {
                std_chars_format_scientific
            } else {
                if (type_ as i32) == (('f' as libc::c_char) as i32) {
                    std_chars_format_fixed
                } else {
                    std_chars_format_general
                }
            }
        };
        let mut text: Vec<libc::c_char> = vec![0];
        let _dtor_text = DestroyGuard::new(&raw mut text);
        {
            let mut size: usize = 64_usize;
            'loop_: while true {
                'for_body: {
                    {
                        (text).pop();
                        (text).resize((size) as usize, 0);
                        (text).push(0)
                    };
                    let mut begin: *mut libc::c_char = (text).as_mut_ptr();
                    let mut end: *mut libc::c_char = begin.offset((size) as isize);
                    let mut result: std_to_chars_result = if ((*this)._M_spec.has_precision)
                        || (((type_ as i32) != (0))
                            && ((type_ as i32) != (('a' as libc::c_char) as i32)))
                    {
                        to_chars_162(begin, end, value, format, precision)
                    } else {
                        if (type_ as i32) == (('a' as libc::c_char) as i32) {
                            to_chars_161(begin, end, value, format)
                        } else {
                            to_chars_160(begin, end, value)
                        }
                    };
                    if (result.ec) == (0_i32) {
                        {
                            (text).pop();
                            (text).resize(
                                ((((result.ptr as usize)
                                    .wrapping_sub(begin as usize)
                                    .cast_signed()
                                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                                    as i64) as usize) as usize,
                                0,
                            );
                            (text).push(0)
                        };
                        __return.write(std::mem::replace(&mut text, vec![0]));
                        return;
                    }
                }
                size = (size).wrapping_mul(4_usize);
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std___format___float_formatter_char_ {
    fn default() -> Self {
        unsafe {
            std___format___float_formatter_char_ {
                _M_spec: <std___format___spec>::default(),
            }
        }
    }
}
pub type std___format___kind = i32;
pub const std___format___kind_none: std___format___kind = 0;
pub const std___format___kind_boolean: std___format___kind = 1;
pub const std___format___kind_character: std___format___kind = 2;
pub const std___format___kind_integer: std___format___kind = 3;
pub const std___format___kind_unsigned_integer: std___format___kind = 4;
pub const std___format___kind_long_integer: std___format___kind = 5;
pub const std___format___kind_unsigned_long_integer: std___format___kind = 6;
pub const std___format___kind_widest_integer: std___format___kind = 7;
pub const std___format___kind_unsigned_widest_integer: std___format___kind = 8;
pub const std___format___kind_single: std___format___kind = 9;
pub const std___format___kind_real: std___format___kind = 10;
pub const std___format___kind_long_real: std___format___kind = 11;
pub const std___format___kind_c_string: std___format___kind = 12;
pub const std___format___kind_string: std___format___kind = 13;
pub const std___format___kind_pointer: std___format___kind = 14;
pub const std___format___kind_handle: std___format___kind = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 1] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 1] , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ ; 2] , }
impl std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { fn default() -> Self { unsafe { std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [<std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default(); 2] , } } } }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
impl std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ { }
pub unsafe fn __get_locale_pointer_186(loc: LvalueRef<Const<std_locale>>) -> *const std_locale {
    let loc = loc.as_ptr() as *const std_locale;
    return loc;
}pub unsafe fn make_format_args_187 ( ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_{
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ { _M_args : [ <std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ >::default() , ] , } ;
}pub unsafe fn make_format_args_188 ( args_0: LvalueRef<i32 >, args_1 : *const [ libc::c_char ; 2] , ) -> std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_{
    let args_0 = args_0.as_ptr() as *mut i32;
    return std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ { _M_args : [ std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_int ( LvalueRef ::bind ( args_0 ) , ) , std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_S_make_3_const_chararr2arr ( args_1 , ) , ] , } ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___format___runtime_string_char_ {
    pub _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std___format___runtime_string_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___format___runtime_string_char_ {
    fn default() -> Self {
        unsafe {
            std___format___runtime_string_char_ {
                _M_text: <std_basic_string_view_char__std_char_traits_char__>::default(),
            }
        }
    }
}
pub unsafe fn __format_to_189(
    out: LvalueRef<Vec<libc::c_char>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
    mut loc: *const std_locale,
) {
    let out = out.as_ptr() as *mut Vec<libc::c_char>;
    object!(
        parse,
        std_basic_format_parse_context_char_::constructor_1(format, 0_usize)
    );
    object!(context, std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::constructor_1(args , back_inserter_0 ( LvalueRef ::bind ( out ) , ) , loc ));
    'loop_: while (std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
        != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse)))
    {
        let mut it: *const libc::c_char =
            std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse));
        let mut c: libc::c_char = *it;
        if ((c as i32) != (('{' as libc::c_char) as i32))
            && ((c as i32) != (('}' as libc::c_char) as i32))
        {
            {
                let mut __tmp_129 = { c };
                (*out).pop();
                (*out).push(__tmp_129);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        it.prefix_inc();
        if ((it) != (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            && (((*it) as i32) == (c as i32))
        {
            {
                let mut __tmp_130 = { c };
                (*out).pop();
                (*out).push(__tmp_130);
                (*out).push(0)
            };
            std_basic_format_parse_context_char_::advance_to(
                LvalueRef::bind(&raw mut parse),
                it.offset((1) as isize),
            );
            continue 'loop_;
        }
        if (c as i32) == (('}' as libc::c_char) as i32) {
            __throw_format_error_163(c"format error: unmatched \'}\' in format string".as_ptr());
        }
        if {
            temporary!(__tmp_131: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
            (std_basic_string_view_char__std_char_traits_char__::find_47(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_131,
                        std_basic_string_view_char__std_char_traits_char__::constructor_5_1(
                            &raw mut __tmp_131,
                            it,
                            std_basic_format_parse_context_char_::end(LvalueRef::bind(
                                &raw const parse
                            ),)
                        )
                    ))),
                ),
                '}' as libc::c_char,
                0_usize,
            )) == (18446744073709551615 as usize)
        } {
            __unmatched_left_brace_169();
        }
        let mut id: usize = 0_usize;
        if (((*it) as i32) == (('}' as libc::c_char) as i32))
            || (((*it) as i32) == ((':' as libc::c_char) as i32))
        {
            id = std_basic_format_parse_context_char_::next_arg_id(LvalueRef::bind(&raw mut parse));
        } else {
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
            object!(
                parser,
                std___format___spec_parser_char_::constructor_1(LvalueRef::bind(&mut parse))
            );
            id = std___format___spec_parser_char_::arg_id(LvalueRef::bind(&raw mut parser));
            it = parser.first;
            if ((it)
                == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
                || ((((*it) as i32) != (('}' as libc::c_char) as i32))
                    && (((*it) as i32) != ((':' as libc::c_char) as i32)))
            {
                __invalid_arg_id_168();
            }
        }
        if ((*it) as i32) == ((':' as libc::c_char) as i32) {
            it.prefix_inc();
        }
        std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(&raw mut parse), it);
        {
            temporary!(__tmp_132: std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__ = ZeroInitialization::zero_init());
            {
                let __object = & ( * (temporary!(__tmp_132 = std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_::arg ( LvalueRef::bind(&raw const context ) , id , ) ) ) ) ;
                let _context: *mut std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char_  = & mut context ;
                std_basic_format_arg_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::_M_format ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut parse ) , LvalueRef ::bind ( _context ) , )
            }
        };
        if ((std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
            == (std_basic_format_parse_context_char_::end(LvalueRef::bind(&raw const parse))))
            || (((*std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse)))
                as i32)
                != (('}' as libc::c_char) as i32))
        {
            __unmatched_left_brace_169();
        }
        ({
            let __object = &raw mut parse;
            let _it: *const libc::c_char =
                std_basic_format_parse_context_char_::begin(LvalueRef::bind(&raw const parse))
                    .offset((1) as isize);
            std_basic_format_parse_context_char_::advance_to(LvalueRef::bind(__object), _it)
        });
    }
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub unsafe fn constructor_1_1(this: *mut Self, text: *const [libc::c_char; 6]) {
        std_basic_string_view_char__std_char_traits_char__::constructor_4(
            &raw mut (*this)._M_text,
            (*text).as_ptr(),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    _M_text: std_basic_string_view_char__std_char_traits_char__,
}
impl std_basic_format_string_char__int__const_char__ref_arr2arr_ {
    pub unsafe fn get(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this =
            this.as_ptr() as *const std_basic_format_string_char__int__const_char__ref_arr2arr_;
        return (*this)._M_text;
    }
}
pub unsafe fn vformat_190(
    __return: *mut Vec<libc::c_char>,
    loc: LvalueRef<Const<std_locale>>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let loc = loc.as_ptr() as *const std_locale;
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    __format_to_189(
        LvalueRef::bind(&mut out),
        format,
        args,
        __get_locale_pointer_186(LvalueRef::bind(loc)),
    );
    __return.write(std::mem::replace(&mut out, vec![0]));
    return;
}
pub unsafe fn vprint_nonunicode_191(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut format: std_basic_string_view_char__std_char_traits_char__,
    mut args : std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__,
) {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    object!(
        ok,
        std_basic_ostream_char__sentry::constructor_1(LvalueRef::bind(stream))
    );
    if std_basic_ostream_char__sentry::to_bool(LvalueRef::bind(&raw const ok)) {
        object!(text, Vec<libc::c_char>, |text| {
            temporary!(__tmp_133: std_locale = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_133,
                    std_ios_base::getloc(
                        LvalueRef::bind(&raw const (*(*stream).__vbase_ptr).__base),
                        &raw mut __tmp_133,
                    )
                );
                vformat_190(text, LvalueRef::bind(&mut __tmp_133), format, args)
            }
        });
        let mut size: isize = ((text).len() - 1) as isize;
        if (std_basic_streambuf_char__std_char_traits_char__::sputn(
            LvalueRef::bind(
                &raw mut (*std_basic_ios_char__std_char_traits_char__::rdbuf_16(LvalueRef::bind(
                    &raw const (*(*stream).__vbase_ptr),
                ))),
            ),
            ((text).as_mut_ptr()).cast_const(),
            size,
        )) != (size)
        {
            std_basic_ios_char__std_char_traits_char__::setstate(
                LvalueRef::bind(&raw mut (*(*stream).__vbase_ptr)),
                1 as std__Ios_Iostate,
            );
        }
    }
}
pub unsafe fn println_192(
    stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>,
    mut format: std_basic_format_string_char__int__const_char__ref_arr2arr_,
    args_2: RvalueRef<i32>,
    args_3: *const [libc::c_char; 2],
) {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    let args_2 = args_2.as_ptr() as *mut i32;
    object!(line, Vec<libc::c_char>, |line| {
        temporary!(__tmp_134: std_basic_string_view_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_135: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_134 = std_basic_format_string_char__int__const_char__ref_arr2arr_::get(
                    LvalueRef::bind(&raw const format),
                )
            );
            temporary!(__tmp_135 = CxxAllocator::zero_init());
            basic_string_construct_193(
                line,
                LvalueRef::bind(&mut __tmp_134),
                LvalueRef::bind(&mut __tmp_135),
            )
        }
    });
    {
        (line).pop();
        (line).push('\n' as libc::c_char);
        (line).push(0)
    };
    {
        temporary!(__tmp_136: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___2_ = ZeroInitialization::zero_init());
        vprint_nonunicode_191(
            LvalueRef::bind(stream),
            basic_string_convert_164(LvalueRef::bind(&line)),
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_136 = make_format_args_188 ( LvalueRef ::bind ( args_2 ) , args_3 , ) ) )) ;
                __v
            },
        )
    };
}
pub unsafe fn println_194(stream: LvalueRef<std_basic_ostream_char__std_char_traits_char__>) {
    let stream = stream.as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__;
    {
        temporary!(__tmp_137: std___format___arg_store_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char___0_ = ZeroInitialization::zero_init());
        vprint_nonunicode_191(
            LvalueRef::bind(stream),
            {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_4(
                    &raw mut __v,
                    c"\n".as_ptr(),
                );
                __v
            },
            {
                let mut __v: std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__  = ZeroInitialization::zero_init();
                std_basic_format_args_std_basic_format_context_std_back_insert_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char_____char__::constructor_2_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_137 = make_format_args_187 ( ) ) )) ;
                __v
            },
        )
    };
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
impl std_basic_iostream_char__std_char_traits_char__ {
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
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_istream_char__std_char_traits_char__::constructor_1_base(
            &raw mut (*this).__base,
            false,
            buffer,
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_1_base(
            &raw mut (*this).__base_1,
            false,
            buffer,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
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
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_istream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        (&raw mut (*(&raw mut (*this).__base_1)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_ostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base_1,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
    }
}
impl Destructible for std_basic_iostream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_iostream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_iostream_char__std_char_traits_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base_1));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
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
pub static mut __cpp2rust_cout_buffer_195: std::cell::LazyCell<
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
                &mut **std::cell::LazyCell::force_mut(&mut *&raw mut __cpp2rust_cout_buffer_195),
            ))
        });
        __static
    }
});
pub static mut cout_197: std::cell::LazyCell<Box<std_basic_ostream_char__std_char_traits_char__>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: Box<std_basic_ostream_char__std_char_traits_char__> = {
                let mut __v: Box<std_basic_ostream_char__std_char_traits_char__> =
                    Box::new(ZeroInitialization::zero_init());
                std_basic_ostream_char__std_char_traits_char__::constructor_1(
                    &raw mut *__v,
                    &mut (*&mut **std::cell::LazyCell::force_mut(
                        &mut *&raw mut __cpp2rust_cout_buffer_195,
                    ))
                        .__base
                        as *mut std_basic_streambuf_char__std_char_traits_char__,
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    &mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_197),
                ))
            });
            __static
        }
    });
pub static mut dynamic_extent_198: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
impl std_span_char__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *mut libc::c_char, mut count: usize) {
        (&raw mut (*this).data_).write(if (count) == (0_usize) {
            std::ptr::null_mut()
        } else {
            to_address_3(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_char__18446744073709551615_::__check(count);
    }
}
impl std_span_char__18446744073709551615_ {
    pub unsafe fn constructor_3_2(
        this: *mut Self,
        mut first: *mut libc::c_char,
        mut last: *mut libc::c_char,
    ) {
        (&raw mut (*this).data_).write(if (first) == (last) {
            std::ptr::null_mut()
        } else {
            to_address_3(first)
        });
        (&raw mut (*this).size_).write(
            (((last as usize).wrapping_sub(first as usize).cast_signed()
                / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64) as usize,
        );
        std_span_char__18446744073709551615_::__check((*this).size_);
    }
}
impl std_span_char__18446744073709551615_ {
    pub unsafe fn constructor_4_3(this: *mut Self, array: *mut [libc::c_char; 16]) {
        (&raw mut (*this).data_).write((*array).as_mut_ptr());
        (&raw mut (*this).size_).write(16_u64 as usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_char__18446744073709551615_ {
    data_: *mut libc::c_char,
    size_: usize,
}
impl std_span_char__18446744073709551615_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_span_char__18446744073709551615_;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_span_char__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_span_char__18446744073709551615_;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_span_char__18446744073709551615_;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl Default for std_span_char__18446744073709551615_ {
    fn default() -> Self {
        unsafe {
            std_span_char__18446744073709551615_ {
                data_: std::ptr::null_mut(),
                size_: 0_usize,
            }
        }
    }
}
impl std_span_char__18446744073709551615_ {}
impl std_span_char__18446744073709551615_ {}
impl std_span_char__18446744073709551615_ {}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_basic_spanbuf_char__std_char_traits_char__ {
    pub __base: std_basic_streambuf_char__std_char_traits_char__,
    mode_: std__Ios_Openmode,
    chars_: std_span_char__18446744073709551615_,
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    const __VTABLE_0: std_basic_streambuf_char__std_char_traits_char___VTable =
        std_basic_streambuf_char__std_char_traits_char___VTable {
            __type: TypeInfo::of::<std_basic_spanbuf_char__std_char_traits_char__>(
                c"St13basic_spanbufIcSt11char_traitsIcEE",
            ),
            __cast: |__this, __type| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_spanbuf_char__std_char_traits_char__,
                    __base
                ) as *mut std_basic_spanbuf_char__std_char_traits_char__;
                if __type == ::std::any::TypeId::of::<()>() {
                    return __p.cast();
                }
                if __type
                    == ::std::any::TypeId::of::<std_basic_spanbuf_char__std_char_traits_char__>()
                {
                    return __p.cast();
                }
                ::core::ptr::null_mut()
            },
            __delete: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_spanbuf_char__std_char_traits_char__,
                    __base
                ) as *mut std_basic_spanbuf_char__std_char_traits_char__;
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p));
            },
            __destroy: |__this| unsafe {
                let __p = derived_ptr!(
                    __this,
                    std_basic_spanbuf_char__std_char_traits_char__,
                    __base
                ) as *mut std_basic_spanbuf_char__std_char_traits_char__;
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
                std_basic_spanbuf_char__std_char_traits_char__::setbuf(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std_basic_spanbuf_char__std_char_traits_char__,
                        __base
                    )
                        as *mut std_basic_spanbuf_char__std_char_traits_char__),
                    __a0,
                    __a1,
                )
            },
            seekoff: |__this, __a0, __a1, __a2| unsafe {
                std_basic_spanbuf_char__std_char_traits_char__::seekoff(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std_basic_spanbuf_char__std_char_traits_char__,
                        __base
                    )
                        as *mut std_basic_spanbuf_char__std_char_traits_char__),
                    __a0,
                    __a1,
                    __a2,
                )
            },
            seekpos: |__this, __a0, __a1| unsafe {
                std_basic_spanbuf_char__std_char_traits_char__::seekpos(
                    LvalueRef::bind(derived_ptr!(
                        __this.as_ptr() as *mut std_basic_streambuf_char__std_char_traits_char__,
                        std_basic_spanbuf_char__std_char_traits_char__,
                        __base
                    )
                        as *mut std_basic_spanbuf_char__std_char_traits_char__),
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
    pub unsafe fn setbuf_virtual(
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
        __a0: *mut libc::c_char,
        __a1: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        std_basic_streambuf_char__std_char_traits_char__::setbuf_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
    pub unsafe fn seekoff_virtual(
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
        __a0: i64,
        __a1: std__Ios_Seekdir,
        __a2: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
            __a2,
        )
    }
    pub unsafe fn seekpos_virtual(
        this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>,
        __a0: std_fpos___mbstate_t_,
        __a1: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        std_basic_streambuf_char__std_char_traits_char__::seekpos_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__,
                __base
            )
                as *mut std_basic_streambuf_char__std_char_traits_char__),
            __a0,
            __a1,
        )
    }
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_spanbuf_char__std_char_traits_char__) {
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_spanbuf_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__;
        let __p = base_ptr!(__p, __base) as *mut std_basic_streambuf_char__std_char_traits_char__;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_spanbuf_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
    ) {
        std_basic_streambuf_char__std_char_traits_char__::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std_basic_spanbuf_char__std_char_traits_char__::__VTABLE_0,
        ));
        (&raw mut (*this).mode_).write(mode);
        (&raw mut (*this).chars_).write(<std_span_char__18446744073709551615_>::default());
        std_basic_spanbuf_char__std_char_traits_char__::span_10(LvalueRef::bind(this), chars);
    }
    pub unsafe fn span_9(this: LvalueRef<Const<Self>>) -> std_span_char__18446744073709551615_ {
        let this = this.as_ptr() as *const std_basic_spanbuf_char__std_char_traits_char__;
        if std_basic_spanbuf_char__std_char_traits_char__::__has(
            LvalueRef::bind(this),
            16 as std__Ios_Openmode,
        ) {
            return {
                let mut __v: std_span_char__18446744073709551615_ = ZeroInitialization::zero_init();
                std_span_char__18446744073709551615_::constructor_3_2(
                    &raw mut __v,
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        &raw const (*this).__base,
                    )),
                    std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    )),
                );
                __v
            };
        }
        return (*this).chars_;
    }
    pub unsafe fn span_10(this: LvalueRef<Self>, mut chars: std_span_char__18446744073709551615_) {
        let this = this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__;
        (*this).chars_ = chars;
        let mut begin: *mut libc::c_char =
            std_span_char__18446744073709551615_::data(LvalueRef::bind(&raw const chars));
        let mut end: *mut libc::c_char = begin.offset(
            (std_span_char__18446744073709551615_::size(LvalueRef::bind(&raw const chars)))
                as isize,
        );
        if std_basic_spanbuf_char__std_char_traits_char__::__has(
            LvalueRef::bind((this).cast_const()),
            16 as std__Ios_Openmode,
        ) {
            std_basic_streambuf_char__std_char_traits_char__::setp(
                LvalueRef::bind(&raw mut (*this).__base),
                begin,
                end,
            );
            if std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind((this).cast_const()),
                2 as std__Ios_Openmode,
            ) {
                std_basic_streambuf_char__std_char_traits_char__::pbump(
                    LvalueRef::bind(&raw mut (*this).__base),
                    std_span_char__18446744073709551615_::size(LvalueRef::bind(&raw const chars))
                        as i32,
                );
            }
        }
        if std_basic_spanbuf_char__std_char_traits_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        ) {
            {
                let _begin: *mut libc::c_char = begin;
                let _next: *mut libc::c_char = begin;
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(&raw mut (*this).__base),
                    _begin,
                    _next,
                    end,
                )
            };
        }
    }
    unsafe fn setbuf(
        this: LvalueRef<Self>,
        mut chars: *mut libc::c_char,
        mut n: isize,
    ) -> *mut std_basic_streambuf_char__std_char_traits_char__ {
        let this = this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__;
        std_basic_spanbuf_char__std_char_traits_char__::span_10(LvalueRef::bind(this), {
            let mut __v: std_span_char__18446744073709551615_ = ZeroInitialization::zero_init();
            std_span_char__18446744073709551615_::constructor_2_1(&raw mut __v, chars, n as usize);
            __v
        });
        return &mut (*this).__base as *mut std_basic_streambuf_char__std_char_traits_char__;
    }
    unsafe fn seekoff(
        this: LvalueRef<Self>,
        mut offset: i64,
        mut from: std__Ios_Seekdir,
        mut which: std__Ios_Openmode,
    ) -> std_fpos___mbstate_t_ {
        let this = this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__;
        let mut reads: bool = (({
            let _a: std__Ios_Openmode = which;
            operator_bitand_51(_a, 8 as std__Ios_Openmode)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
        let mut writes: bool = (({
            let _a: std__Ios_Openmode = which;
            operator_bitand_51(_a, 16 as std__Ios_Openmode)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
        let mut size: i64 =
            std_span_char__18446744073709551615_::size(LvalueRef::bind(&raw const (*this).chars_))
                as i64;
        let mut base: i64 = 0_i64;
        if (from as i32) == ((2 as std__Ios_Seekdir) as i32) {
            base = if (std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind((this).cast_const()),
                16 as std__Ios_Openmode,
            )) && (!(std_basic_spanbuf_char__std_char_traits_char__::__has(
                LvalueRef::bind((this).cast_const()),
                8 as std__Ios_Openmode,
            ))) {
                ((std_basic_streambuf_char__std_char_traits_char__::pptr(LvalueRef::bind(
                    &raw const (*this).__base,
                )) as usize)
                    .wrapping_sub(std_basic_streambuf_char__std_char_traits_char__::pbase(
                        LvalueRef::bind(&raw const (*this).__base),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64
            } else {
                size
            };
        } else if (from as i32) == ((1 as std__Ios_Seekdir) as i32) {
            if (reads as i32) == (writes as i32) {
                return {
                    let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                    std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                    __v
                };
            }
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
        if ((target) < (0_i64))
            || ((target) > (size))
            || ((!(reads)) && (!(writes)))
            || (((target) != (0_i64))
                && (((reads)
                    && ((std_basic_streambuf_char__std_char_traits_char__::gptr(
                        LvalueRef::bind(&raw const (*this).__base),
                    ))
                    .is_null()))
                    || ((writes)
                        && ((std_basic_streambuf_char__std_char_traits_char__::pptr(
                            LvalueRef::bind(&raw const (*this).__base),
                        ))
                        .is_null()))))
        {
            return {
                let mut __v: std_fpos___mbstate_t_ = ZeroInitialization::zero_init();
                std_fpos___mbstate_t_::constructor_2(&raw mut __v, -1_i32 as i64);
                __v
            };
        }
        if reads {
            {
                let __object = &raw mut (*this).__base;
                let _begin: *mut libc::c_char =
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    ));
                let _next: *mut libc::c_char =
                    std_basic_streambuf_char__std_char_traits_char__::eback(LvalueRef::bind(
                        &raw const (*this).__base,
                    ))
                    .offset((target) as isize);
                let _end: *mut libc::c_char =
                    std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    ));
                std_basic_streambuf_char__std_char_traits_char__::setg(
                    LvalueRef::bind(__object),
                    _begin,
                    _next,
                    _end,
                )
            };
        }
        if writes {
            {
                let __object = &raw mut (*this).__base;
                let _begin: *mut libc::c_char =
                    std_basic_streambuf_char__std_char_traits_char__::pbase(LvalueRef::bind(
                        &raw const (*this).__base,
                    ));
                let _end: *mut libc::c_char =
                    std_basic_streambuf_char__std_char_traits_char__::epptr(LvalueRef::bind(
                        &raw const (*this).__base,
                    ));
                std_basic_streambuf_char__std_char_traits_char__::setp(
                    LvalueRef::bind(__object),
                    _begin,
                    _end,
                )
            };
            std_basic_streambuf_char__std_char_traits_char__::pbump(
                LvalueRef::bind(&raw mut (*this).__base),
                target as i32,
            );
        }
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
        let this = this.as_ptr() as *mut std_basic_spanbuf_char__std_char_traits_char__;
        return std_basic_spanbuf_char__std_char_traits_char__::seekoff_virtual(
            LvalueRef::bind(this),
            std_fpos___mbstate_t_::to_i64(LvalueRef::bind(&raw const position)),
            0 as std__Ios_Seekdir,
            which,
        );
    }
    unsafe fn __has(this: LvalueRef<Const<Self>>, mut mode: std__Ios_Openmode) -> bool {
        let this = this.as_ptr() as *const std_basic_spanbuf_char__std_char_traits_char__;
        return (({
            let _a: std__Ios_Openmode = (*this).mode_;
            operator_bitand_51(_a, mode)
        }) as i32)
            != (((0) as std__Ios_Openmode) as i32);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_spanstream_char__std_char_traits_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    buffer_: std_basic_spanbuf_char__std_char_traits_char__,
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<std_basic_spanstream_char__std_char_traits_char__>(
            c"St16basic_spanstreamIcSt11char_traitsIcEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_spanstream_char__std_char_traits_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std_basic_spanstream_char__std_char_traits_char__>()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base.__base)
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
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_spanstream_char__std_char_traits_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_spanstream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            ) as *mut std_basic_spanstream_char__std_char_traits_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    unsafe fn delete_virtual(__p: *mut std_basic_spanstream_char__std_char_traits_char__) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    unsafe fn destroy_virtual(this: LvalueRef<std_basic_spanstream_char__std_char_traits_char__>) {
        let __p = this.as_ptr() as *mut std_basic_spanstream_char__std_char_traits_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_spanstream_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
    ) {
        Self::constructor_1_base(this, true, chars, mode)
    }
    pub unsafe fn constructor_1_base(
        this: *mut Self,
        __complete: bool,
        mut chars: std_span_char__18446744073709551615_,
        mut mode: std__Ios_Openmode,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_iostream_char__std_char_traits_char__::constructor_1_base(
            &raw mut (*this).__base,
            false,
            std::ptr::null_mut(),
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_spanstream_char__std_char_traits_char__::__VTABLE_0,
        ));
        std_basic_spanbuf_char__std_char_traits_char__::constructor_3(
            &raw mut (*this).buffer_,
            chars,
            {
                let _a: std__Ios_Openmode = mode;
                operator_bitor_52(_a, {
                    let _a: std__Ios_Openmode = 8 as std__Ios_Openmode;
                    operator_bitor_52(_a, 16 as std__Ios_Openmode)
                })
            },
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
    pub unsafe fn span_9(this: LvalueRef<Const<Self>>) -> std_span_char__18446744073709551615_ {
        let this = this.as_ptr() as *const std_basic_spanstream_char__std_char_traits_char__;
        return std_basic_spanbuf_char__std_char_traits_char__::span_9(LvalueRef::bind(
            &raw const (*this).buffer_,
        ));
    }
}
impl Destructible for std_basic_spanstream_char__std_char_traits_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_spanstream_char__std_char_traits_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_spanstream_char__std_char_traits_char__::__VTABLE_0,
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
    unsafe fn underflow(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr()
            as *mut std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__;
        if !(std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__has(
            LvalueRef::bind((this).cast_const()),
            8 as std__Ios_Openmode,
        )) {
            return char_traits_eof_94() as i32;
        }
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::__update(
            LvalueRef::bind(this),
        );
        if (std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) == (std_basic_streambuf_char__std_char_traits_char__::egptr(LvalueRef::bind(
            &raw const (*this).__base,
        ))) {
            return char_traits_eof_94() as i32;
        }
        return char_traits_to_int_type_92(LvalueRef::bind(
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
            return char_traits_eof_94() as i32;
        }
        if {
            temporary!(__tmp_138: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_138 = char_traits_eof_94() as i32);
                char_traits_eq_int_type_95(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_138))
            }
        } {
            std_basic_streambuf_char__std_char_traits_char__::gbump(
                LvalueRef::bind(&raw mut (*this).__base),
                -1_i32,
            );
            return char_traits_not_eof_200(LvalueRef::bind(&c)) as i32;
        }
        let mut same: bool = {
            temporary!(__tmp_139: libc::c_char = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_139 = char_traits_to_char_type_96(LvalueRef::bind(&c),) as libc::c_char
                );
                char_traits_eq_8(
                    LvalueRef::bind(&mut __tmp_139),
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
            return char_traits_eof_94() as i32;
        }
        std_basic_streambuf_char__std_char_traits_char__::gbump(
            LvalueRef::bind(&raw mut (*this).__base),
            -1_i32,
        );
        if !(same) {
            (*std_basic_streambuf_char__std_char_traits_char__::gptr(LvalueRef::bind(
                &raw const (*this).__base,
            ))) = char_traits_to_char_type_96(LvalueRef::bind(&c)) as libc::c_char;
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
            return char_traits_eof_94() as i32;
        }
        if {
            temporary!(__tmp_140: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_140 = char_traits_eof_94() as i32);
                char_traits_eq_int_type_95(LvalueRef::bind(&c), LvalueRef::bind(&mut __tmp_140))
            }
        } {
            return char_traits_not_eof_200(LvalueRef::bind(&c)) as i32;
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
                    temporary!(__tmp_141: *mut libc::c_char = ZeroInitialization::zero_init());
                    CxxVector::assign_iterators(
                        (&mut (*this).data_).bind_lvalue(),
                        (temporary!(__tmp_141 = (*this).buffer_)).bind_parameter_object(),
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
        ))) = char_traits_to_char_type_96(LvalueRef::bind(&c)) as libc::c_char;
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
            operator_bitand_51(_a, bit)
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
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub __vbase_ptr: *mut std_basic_ios_char__std_char_traits_char__,
    pub __vbase: VirtualBase<std_basic_ios_char__std_char_traits_char__>,
    pub __base: std_basic_iostream_char__std_char_traits_char__,
    buffer_: std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__,
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    const __VTABLE_0: std_ios_base_VTable = std_ios_base_VTable {
        __type: TypeInfo::of::<
            std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
        >(c"NSt7__cxx1118basic_stringstreamIcSt11char_traitsIcESaIcEEE"),
        __cast: |__this, __type| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                >()
            {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_iostream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type == ::std::any::TypeId::of::<std_basic_istream_char__std_char_traits_char__>()
            {
                return (base_ptr!(__p, __base.__base)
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
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_iostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_istream_char__std_char_traits_char__,
                    std_basic_ostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base_1)
                    as *mut std_basic_ostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
                )>()
            {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_iostream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base)
                    as *mut std_basic_iostream_char__std_char_traits_char__)
                    .cast();
            }
            if __type
                == ::std::any::TypeId::of::<(
                    std_basic_ostream_char__std_char_traits_char__,
                    std_basic_istream_char__std_char_traits_char__,
                )>()
            {
                return (base_ptr!(__p, __base.__base)
                    as *mut std_basic_istream_char__std_char_traits_char__)
                    .cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = VirtualBase::<std_basic_ios_char__std_char_traits_char__>::owner(
                (derived_ptr!(__this, std_basic_ios_char__std_char_traits_char__, __base)
                    as *mut std_basic_ios_char__std_char_traits_char__) as *mut _,
            )
                as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
    };
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn delete_virtual(
        __p: *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__,
    ) {
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std_basic_stringstream_char__std_char_traits_char___std_allocator_char__>,
    ) {
        let __p = this.as_ptr()
            as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
        let __p = base_ptr!(virtual_base_ptr!(__p, __vbase_ptr), __base) as *mut std_ios_base;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    pub unsafe fn constructor_2(this: *mut Self, mut mode: std__Ios_Openmode) {
        Self::constructor_2_base(this, true, mode)
    }
    pub unsafe fn constructor_2_base(
        this: *mut Self,
        __complete: bool,
        mut mode: std__Ios_Openmode,
    ) {
        (&raw mut (*this).__vbase_ptr).write(VirtualBase::init(
            &raw mut (*this).__vbase,
            __complete,
            (*this).__vbase_ptr,
        ));
        if __complete {
            std_basic_ios_char__std_char_traits_char__::constructor_2((*this).__vbase_ptr);
        }
        (&raw mut (*(&raw mut (*this).__base)).__vbase_ptr).write((*this).__vbase_ptr);
        std_basic_iostream_char__std_char_traits_char__::constructor_2_base(
            &raw mut (*this).__base,
            false,
        );
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        std_basic_stringbuf_char__std_char_traits_char___std_allocator_char__::constructor_2(
            &raw mut (*this).buffer_,
            {
                let _a: std__Ios_Openmode = mode;
                operator_bitor_52(_a, (0) as std__Ios_Openmode)
            },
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
}
impl Destructible for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_stringstream_char__std_char_traits_char___std_allocator_char__;
        VirtualBase::set_owner((*this).__vbase_ptr, this);
        (&raw mut (*(*this).__vbase_ptr).__base.__vptr).write(VPtr::new(
            &std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::__VTABLE_0,
        ));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).buffer_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__vbase));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut buf: [libc::c_char; 16] = [0 as libc::c_char; 16];
    object!(
        os,
        std_basic_spanstream_char__std_char_traits_char__::constructor_1(
            {
                let mut __v: std_span_char__18446744073709551615_ = ZeroInitialization::zero_init();
                std_span_char__18446744073709551615_::constructor_4_3(&raw mut __v, &mut buf);
                __v
            },
            {
                let _a: std__Ios_Openmode = 8 as std__Ios_Openmode;
                operator_bitor_52(_a, 16 as std__Ios_Openmode)
            }
        )
    );
    println_194(LvalueRef::bind(&mut os.__base.__base_1));
    {
        temporary!(__tmp_142: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_142 = 1);
            println_192(
                LvalueRef::bind(&mut os.__base.__base_1),
                {
                    let mut __v: std_basic_format_string_char__int__const_char__ref_arr2arr_ =
                        ZeroInitialization::zero_init();
                    std_basic_format_string_char__int__const_char__ref_arr2arr_::constructor_1_1(
                        &raw mut __v,
                        &std::mem::transmute(*b"{}-{}\0"),
                    );
                    __v
                },
                RvalueRef::bind(&mut __tmp_142),
                &std::mem::transmute(*b"x\0"),
            )
        }
    };
    object!(
        txt,
        std_basic_string_view_char__std_char_traits_char__,
        |txt| {
            temporary!(__tmp_143: std_span_char__18446744073709551615_ = ZeroInitialization::zero_init());
            std_basic_string_view_char__std_char_traits_char__::constructor_6_2(
                txt,
                RvalueRef::bind(temporary!(
                    __tmp_143 = std_basic_spanstream_char__std_char_traits_char__::span_9(
                        LvalueRef::bind(&raw const os),
                    )
                )),
            )
        }
    );
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_12(
                LvalueRef::bind(
                    &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_197)),
                ),
                std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                    &raw const txt,
                )) as u64,
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__));
        let _chars: std_basic_string_view_char__std_char_traits_char__ = txt;
        operator_shl_10(LvalueRef::bind(_out), _chars)
    };
    object!(v, CxxVector<libc::c_char>, |v| Constructor::construct(
        v,
        ((&mut (CxxInitializerList::new(
            &mut (['a' as libc::c_char, 'b' as libc::c_char,]) as *const libc::c_char,
            2
        )))
            .bind_parameter_object(),)
    ));
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ = &mut (*(({
            let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
                &mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_197));
            operator_shl_10(LvalueRef::bind(_out), {
                let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char__std_char_traits_char__::constructor_6_3(
                    &raw mut __v,
                    LvalueRef::bind(&mut v),
                );
                __v
            })
        })
        .as_ptr()
            as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    object!(
        in_,
        std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::constructor_2(
            8 as std__Ios_Openmode
        )
    );
    println_194(LvalueRef::bind(&mut in_.__base.__base_1));
    {
        let _out: *mut std_basic_ostream_char__std_char_traits_char__ =
            &mut (*((std_basic_ostream_char__std_char_traits_char__::operator_shl_6(
                LvalueRef::bind(
                    &raw mut (*&mut **std::cell::LazyCell::force_mut(&mut *&raw mut cout_197)),
                ),
                std_basic_ios_char__std_char_traits_char__::bad(LvalueRef::bind(
                    &raw const (*in_.__vbase_ptr),
                )),
            ))
            .as_ptr() as *mut std_basic_ostream_char__std_char_traits_char__));
        operator_shl_128(LvalueRef::bind(_out), '\n' as libc::c_char)
    };
    0
}
pub unsafe fn to_address_3(mut p: *mut libc::c_char) -> *mut libc::c_char {
    return p;
}
pub unsafe fn allocator_operator_EqualEqual_201(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_locale_facet>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_locale_facet>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_202(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn basic_string_construct_203(
    __return: *mut Vec<libc::c_char>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) {
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    if (pos) > ((*other).len() - 1) {
        std::process::abort();
    }
    __return .write ( { temporary!(__tmp_145: u64 = ZeroInitialization::zero_init());std::slice::from_raw_parts( (  * other   ).as_ptr() . offset ( ( pos ) as isize )  ,    ( { temporary!(__tmp_145 =   n as u64   );   * match ( & mut ((   ((  * other   ).len() - 1) as u64   ) . wrapping_sub (   pos as u64   ) ) as *const u64  ,) { (__tmp_144,) => { {let __a: *const _ =  & mut __tmp_145 ; let __b: *const _ =  __tmp_144  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } }    } ) as usize    ).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() } ) ;
    return;
}
pub unsafe fn basic_string_construct_165(
    __return: *mut Vec<libc::c_char>,
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while (first) != (last) {
        'for_body: {
            {
                let mut __tmp_146 = { *first };
                (string).pop();
                (string).push(__tmp_146);
                (string).push(0)
            };
        }
        first.prefix_inc();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_construct_125(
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
                let mut __tmp_147 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_147);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}pub unsafe fn basic_string_rbegin_123 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_148: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_148 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}pub unsafe fn basic_string_rend_124 ( self_: LvalueRef<Vec<libc::c_char> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____{
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_149: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_149 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_append_182(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Const<Vec<libc::c_char>>>,
    mut pos: usize,
    mut n: usize,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_150: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).append_chars(
                (*temporary!(
                    __tmp_150,
                    basic_string_construct_203(&raw mut __tmp_150, LvalueRef::bind(other), pos, n,)
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_183(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut pos: usize,
    mut n: usize,
    mut c: libc::c_char,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_151: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_151 = vec![c; (n) as usize]
                        .iter()
                        .cloned()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                ))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_127(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut c: libc::c_char,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_153: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_153 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_152,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_152).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_154: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(
                    __tmp_154 = vec![c; (1_usize) as usize]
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
pub unsafe fn basic_string_convert_164(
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
pub unsafe fn basic_string_construct_193(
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
pub unsafe fn basic_string_append_180(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_155 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_156 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_155, __tmp_156).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_8(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_7(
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
pub unsafe fn char_traits_copy_93(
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
pub unsafe fn char_traits_copy_98(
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
pub unsafe fn char_traits_eof_94() -> i32 {
    return -1_i32 as i32;
}
pub unsafe fn char_traits_eof_99() -> u32 {
    return -1_i32 as u32;
}
pub unsafe fn char_traits_to_int_type_92(c: LvalueRef<Const<libc::c_char>>) -> i32 {
    let c = c.as_ptr() as *const libc::c_char;
    {
        return ((*c) as u8) as i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_int_type_97(c: LvalueRef<Const<i32>>) -> u32 {
    let c = c.as_ptr() as *const i32;
    {
        {
            return (*c) as u32;
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn char_traits_to_char_type_96(c: LvalueRef<Const<i32>>) -> libc::c_char {
    let c = c.as_ptr() as *const i32;
    return (*c) as libc::c_char;
}
pub unsafe fn char_traits_to_char_type_101(c: LvalueRef<Const<u32>>) -> i32 {
    let c = c.as_ptr() as *const u32;
    return (*c) as i32;
}
pub unsafe fn char_traits_eq_int_type_95(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_int_type_100(
    a: LvalueRef<Const<u32>>,
    b: LvalueRef<Const<u32>>,
) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_not_eof_200(c: LvalueRef<Const<i32>>) -> i32 {
    let c = c.as_ptr() as *const i32;
    return if (*c) == (-1_i32 as i32) { 0 } else { *c };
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
            &mut (*((Self::operator_inc_7(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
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
        __return.write(Self::operator_post_inc_8(LvalueRef::bind(&raw mut (*a)), 0));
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
            &mut (*((Self::operator_inc_7(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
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
        __return.write(Self::operator_post_inc_8(LvalueRef::bind(&raw mut (*a)), 0));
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
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct __locale_data;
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
impl MoveAssignable for std_basic_spanbuf_char__std_char_traits_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_basic_spanbuf_char__std_char_traits_char__::move_assign is never defined")
    }
}
impl MoveAssignable for std_basic_spanstream_char__std_char_traits_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_spanstream_char__std_char_traits_char__::move_assign is never defined"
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
impl MoveAssignable for std_basic_stringstream_char__std_char_traits_char___std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_stringstream_char__std_char_traits_char___std_allocator_char__::move_assign is never defined"
        )
    }
}
::libcc2rs::foreign_function_unsafe!(uselocale_foreign = uselocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(duplocale_foreign = duplocale(a0: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(newlocale_foreign = newlocale(a0: i32 , a1: *const libc::c_char , a2: *mut __locale_struct , ) -> *mut __locale_struct );
::libcc2rs::foreign_function_unsafe!(freelocale_foreign = freelocale(a0: *mut __locale_struct , ) -> ());
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const size_4);
    std::cell::LazyCell::force(&*&raw const data_5);
    std::cell::LazyCell::force(&*&raw const npos_6);
    std::cell::LazyCell::force(&*&raw const none_15);
    std::cell::LazyCell::force(&*&raw const ctype_16);
    std::cell::LazyCell::force(&*&raw const numeric_17);
    std::cell::LazyCell::force(&*&raw const collate_18);
    std::cell::LazyCell::force(&*&raw const time_19);
    std::cell::LazyCell::force(&*&raw const monetary_20);
    std::cell::LazyCell::force(&*&raw const messages_21);
    std::cell::LazyCell::force(&*&raw const all_22);
    std::cell::LazyCell::force(&*&raw const boolalpha_58);
    std::cell::LazyCell::force(&*&raw const dec_59);
    std::cell::LazyCell::force(&*&raw const fixed_60);
    std::cell::LazyCell::force(&*&raw const hex_61);
    std::cell::LazyCell::force(&*&raw const internal_62);
    std::cell::LazyCell::force(&*&raw const left_63);
    std::cell::LazyCell::force(&*&raw const oct_64);
    std::cell::LazyCell::force(&*&raw const right_65);
    std::cell::LazyCell::force(&*&raw const scientific_66);
    std::cell::LazyCell::force(&*&raw const showbase_67);
    std::cell::LazyCell::force(&*&raw const showpoint_68);
    std::cell::LazyCell::force(&*&raw const showpos_69);
    std::cell::LazyCell::force(&*&raw const skipws_70);
    std::cell::LazyCell::force(&*&raw const unitbuf_71);
    std::cell::LazyCell::force(&*&raw const uppercase_72);
    std::cell::LazyCell::force(&*&raw const adjustfield_73);
    std::cell::LazyCell::force(&*&raw const basefield_74);
    std::cell::LazyCell::force(&*&raw const floatfield_75);
    std::cell::LazyCell::force(&*&raw const badbit_76);
    std::cell::LazyCell::force(&*&raw const eofbit_77);
    std::cell::LazyCell::force(&*&raw const failbit_78);
    std::cell::LazyCell::force(&*&raw const goodbit_79);
    std::cell::LazyCell::force(&*&raw const app_80);
    std::cell::LazyCell::force(&*&raw const ate_81);
    std::cell::LazyCell::force(&*&raw const binary_82);
    std::cell::LazyCell::force(&*&raw const in_83);
    std::cell::LazyCell::force(&*&raw const out_84);
    std::cell::LazyCell::force(&*&raw const trunc_85);
    std::cell::LazyCell::force(&*&raw const noreplace_86);
    std::cell::LazyCell::force(&*&raw const beg_87);
    std::cell::LazyCell::force(&*&raw const cur_88);
    std::cell::LazyCell::force(&*&raw const end_89);
    std::cell::LazyCell::force(&*&raw const upper_104);
    std::cell::LazyCell::force(&*&raw const lower_105);
    std::cell::LazyCell::force(&*&raw const alpha_106);
    std::cell::LazyCell::force(&*&raw const digit_107);
    std::cell::LazyCell::force(&*&raw const xdigit_108);
    std::cell::LazyCell::force(&*&raw const space_109);
    std::cell::LazyCell::force(&*&raw const print_110);
    std::cell::LazyCell::force(&*&raw const graph_111);
    std::cell::LazyCell::force(&*&raw const cntrl_112);
    std::cell::LazyCell::force(&*&raw const punct_113);
    std::cell::LazyCell::force(&*&raw const alnum_114);
    std::cell::LazyCell::force(&*&raw const blank_115);
    std::cell::LazyCell::force(&*&raw const table_size_116);
    std::cell::LazyCell::force(&*&raw const id_32);
    std::cell::LazyCell::force(&*&raw const id_34);
    std::cell::LazyCell::force(&*&raw const id_36);
    std::cell::LazyCell::force(&*&raw const __cpp2rust_cout_buffer_195);
    std::cell::LazyCell::force(&*&raw const cout_197);
    std::cell::LazyCell::force(&*&raw const dynamic_extent_198);
}
