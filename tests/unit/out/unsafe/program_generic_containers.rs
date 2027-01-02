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
pub struct std_integer_sequence_unsigned_long__0__1__2__3_ {
    __empty: EmptyObject,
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
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____
{
    base_: RandomAccessIterator<u32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<u32> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<u32>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<u32> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<u32 >> { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ; object!(position,  RandomAccessIterator<u32>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *const u32 ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : i64 , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ; SubtractionAssignment::subtraction_assignment((& mut ( * this ) . base_ ).bind_lvalue(), (&(  n as isize   )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ { type DifferenceType = i64 ; type ValueType = u32 ; type Pointer = *const u32 ; type Reference = LvalueRef<Const<u32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest_2: *const [libc::c_char; 4],
        rest_3: RvalueRef<f64>,
        rest_4: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut i32;
        let rest_3 = rest_3.as_ptr() as *mut f64;
        let rest_4 = rest_4.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            rest_2,
            RvalueRef::bind(rest_3),
            RvalueRef::bind(rest_4),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {
    pub __base: std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_ {}
impl std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: *const [libc::c_char; 4],
        rest_2: RvalueRef<f64>,
        rest_3: RvalueRef<libc::c_char>,
    ) {
        let rest_2 = rest_2.as_ptr() as *mut f64;
        let rest_3 = rest_3.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_2__double__char_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest_2),
            RvalueRef::bind(rest_3),
        );
        (&raw mut (*this).element).write((*first).as_ptr());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {
    pub __base: std___cpp2rust_tuple_elements_2__double__char_,
    pub element: *const libc::c_char,
}
impl std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_ {}
impl std___cpp2rust_tuple_elements_2__double__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<f64>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut f64;
        let rest = rest.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_3__char_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2__double__char_ {
    pub __base: std___cpp2rust_tuple_elements_3__char_,
    pub element: f64,
}
impl std___cpp2rust_tuple_elements_2__double__char_ {}
impl std___cpp2rust_tuple_elements_3__char_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = first.as_ptr() as *mut libc::c_char;
        _ = <std___cpp2rust_tuple_elements_4_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_3__char_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_4_>,
    pub element: libc::c_char,
}
impl std___cpp2rust_tuple_elements_3__char_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_4_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_4_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_4_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_4_ {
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
pub unsafe fn __cpp2rust_element_1(
    elements: LvalueRef<std___cpp2rust_tuple_elements_3__char_>,
) -> LvalueRef<libc::c_char> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_3__char_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_2__double__char_>,
) -> LvalueRef<f64> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_2__double__char_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_>,
) -> LvalueRef<*const libc::c_char> {
    let elements =
        elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__const_char_ptr__double__char_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_4(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr()
        as *mut std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_int__const_char_ptr__double__char_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: *const [libc::c_char; 4],
        values_2: RvalueRef<f64>,
        values_3: RvalueRef<libc::c_char>,
    ) {
        let values_0 = values_0.as_ptr() as *mut i32;
        let values_2 = values_2.as_ptr() as *mut f64;
        let values_3 = values_3.as_ptr() as *mut libc::c_char;
        std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            values_1,
            RvalueRef::bind(values_2),
            RvalueRef::bind(values_3),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__const_char_ptr__double__char__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__const_char_ptr__double__char_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int__const_char_ptr__double__char_,
}
pub unsafe fn get_5(
    t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>,
) -> LvalueRef<libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    return LvalueRef::bind(
        (__cpp2rust_element_1(LvalueRef::bind(&mut (*t).__elements.__base.__base.__base))).as_ptr()
            as *mut libc::c_char,
    );
}
pub unsafe fn get_6(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<f64> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements.__base.__base))).as_ptr()
            as *mut f64,
    );
}
pub unsafe fn get_7(
    t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>,
) -> LvalueRef<*const libc::c_char> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut *const libc::c_char,
    );
}
pub unsafe fn get_8(t: LvalueRef<std_tuple_int__const_char_ptr__double__char_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    return LvalueRef::bind(
        (__cpp2rust_element_4(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn make_tuple_9(
    values_0: RvalueRef<i32>,
    values_1: *const [libc::c_char; 4],
    values_2: RvalueRef<f64>,
    values_3: RvalueRef<libc::c_char>,
) -> std_tuple_int__const_char_ptr__double__char_ {
    let values_0 = values_0.as_ptr() as *mut i32;
    let values_2 = values_2.as_ptr() as *mut f64;
    let values_3 = values_3.as_ptr() as *mut libc::c_char;
    return {
        let mut __v: std_tuple_int__const_char_ptr__double__char_ = ZeroInitialization::zero_init();
        std_tuple_int__const_char_ptr__double__char_::constructor_3_1(
            &raw mut __v,
            RvalueRef::bind(values_0),
            values_1,
            RvalueRef::bind(values_2),
            RvalueRef::bind(values_3),
        );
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_
{
    __empty: EmptyObject,
}
impl std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ { pub unsafe fn operator_call ( this: LvalueRef<Const<Self>> , mut p : *mut SList_std_basic_string_char___Node , ) { let this =  this.as_ptr() as *const std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_  ; const _: () = assert!(true, "!is_void<T>::value"); ;
;
const _: () = assert!(  ( ::std::mem::size_of::<SList_std_basic_string_char___Node>() ) > ( 0_usize )   , "sizeof(T) > 0"); ;
;
{ let __p = p ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut p: *mut SList_std_basic_string_char___Node , _a1: LvalueRef<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >, mut _a2: TrueType , ) { let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  ; (&raw mut (*this).pointer_).write(p ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_
{
    pub pointer_: *mut SList_std_basic_string_char___Node,
}
impl std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut p: *mut SList_std_basic_string_char___Node , ) { (&raw mut (*this).pointer_).write(p ); } pub unsafe fn __destroy ( this: LvalueRef<Self> , mut p : *mut SList_std_basic_string_char___Node , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  ; let mut deleter : std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ = <std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ >::default() ;
;
;
std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ :: operator_call ( LvalueRef::bind(&raw const deleter ) , p , ) ;
} pub unsafe fn __reset ( this: LvalueRef<Self> , mut p : *mut SList_std_basic_string_char___Node , ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  ; let mut old : *mut SList_std_basic_string_char___Node = ( * this ) . pointer_ ;
;
;
( * this ) . pointer_ = p ;
if ! ( ( old ).is_null() ) { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__destroy ( LvalueRef::bind(this ) , old , ) ;
} } pub unsafe fn __assign_8_struct_SList_class_std_basic_string_char____Node_ptr_struct_std_default_delete_struct_SList_class_std_basic_string_char____Node__1 ( this: LvalueRef<Self> , mut p : *mut SList_std_basic_string_char___Node , _a1: LvalueRef<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >, ) { let this =  this.as_ptr() as *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  ; let _a1 =  _a1.as_ptr() as *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  ; std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__reset ( LvalueRef::bind(this ) , p , ) ;
} }
impl Default for std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { fn default() -> Self { unsafe { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ { pointer_ : std::ptr::null_mut() , } } } }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub unsafe fn construct_1(this: *mut Self, ) { (&raw mut (*this).data_).write(<std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ >::default() ); } }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut SList_std_basic_string_char___Node , ) { std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::constructor_2(&raw mut (*this).data_, p ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { data_ : std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_ , }
impl std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { pub unsafe fn constructor_6(this: *mut Self, other: RvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ >, ) { let other =  other.as_ptr() as *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::constructor_4_1(&raw mut (*this).data_, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) , LvalueRef::bind(& mut ( * other ) . data_ ), TrueType ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *mut SList_std_basic_string_char___Node { let this =  this.as_ptr() as *const std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; return ( * this ) . data_ . pointer_ ;
} pub unsafe fn get ( this: LvalueRef<Const<Self>> , ) -> *mut SList_std_basic_string_char___Node { let this =  this.as_ptr() as *const std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; return ( * this ) . data_ . pointer_ ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; return ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) ;
} pub unsafe fn release ( this: LvalueRef<Self> , ) -> *mut SList_std_basic_string_char___Node { let this =  this.as_ptr() as *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; let mut p : *mut SList_std_basic_string_char___Node = ( * this ) . data_ . pointer_ ;
;
;
( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
return p ;
} }
impl Destructible for std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; if ! ( ( ( * this ) . data_ . pointer_ ).is_null() ) {   { let _p: *mut SList_std_basic_string_char___Node  = ( * this ) . data_ . pointer_ ; std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__destroy ( LvalueRef::bind(&raw mut ( * this ) . data_ ) , _p , ) }   ;
} ( * this ) . data_ . pointer_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ >, ) -> LvalueRef<std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ > { let _noexcept = ::libcc2rs::NoExcept::new(); let this =  this.as_ptr() as *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ; let other =  other.as_ptr() as *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__  ;   { let __object = &raw mut ( * this ) . data_ ; let _p: *mut SList_std_basic_string_char___Node  = std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::release ( LvalueRef::bind(&raw mut ( * other ) ) , ) ; let _arg1: *mut std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_  = & mut ( * other ) . data_ ; std___unique_ptr_data_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node_ptr__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node___true_::__assign_8_struct_SList_class_std_basic_string_char____Node_ptr_struct_std_default_delete_struct_SList_class_std_basic_string_char____Node__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , ) }   ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
pub unsafe fn make_unique_11(
    __return: *mut std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__,
    args: RvalueRef<SList_std_basic_string_char___Node>,
) {
    let args = args.as_ptr() as *mut SList_std_basic_string_char___Node;
    std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_3_2(__return, { let __p: *mut SList_std_basic_string_char___Node  = Box::leak(Box::new(<SList_std_basic_string_char___Node >::zero_init())); SList_std_basic_string_char___Node::constructor_3(__p, RvalueRef::bind(args )) ;
__p } ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct SmallVec_Tracker__2_ {
    buf_: [u8; 8],
    d_: *mut Tracker,
    n_: usize,
    c_: usize,
}
impl SmallVec_Tracker__2_ {
    unsafe fn heap(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const SmallVec_Tracker__2_;
        return (((*this).d_).cast_const()) != ((*this).buf_.as_ptr() as *const Tracker);
    }
    unsafe fn grow(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut SmallVec_Tracker__2_;
        let mut c: usize = ((*this).c_).wrapping_mul(2_usize);
        let mut p: *mut Tracker = throwing_operator_New_12(
            (c as u64).wrapping_mul(::std::mem::size_of::<Tracker>() as u64) as usize,
        ) as *mut Tracker;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).n_) {
                'for_body: {
                    {
                        let __p: *mut Tracker =
                            (p.offset((i) as isize) as *mut ::libc::c_void).cast();
                        Tracker::constructor_3(
                            __p,
                            RvalueRef::bind(&mut (*(*this).d_.offset((i) as isize))),
                        );
                        __p
                    };
                    <Tracker as Destructible>::destroy(LvalueRef::bind(
                        &raw mut (*(*this).d_.offset((i) as isize)),
                    ));
                }
                i.prefix_inc();
            }
        }
        if SmallVec_Tracker__2_::heap(LvalueRef::bind((this).cast_const())) {
            c_free((*this).d_ as *mut ::libc::c_void);
        }
        (*this).d_ = p;
        (*this).c_ = c;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).buf_).write([0_u8; 8]);
        (&raw mut (*this).d_).write((*this).buf_.as_mut_ptr() as *mut Tracker);
        (&raw mut (*this).n_).write(0_usize);
        (&raw mut (*this).c_).write(2_u64 as usize);
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> *mut Tracker {
        let this = this.as_ptr() as *mut SmallVec_Tracker__2_;
        return (*this).d_;
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> *mut Tracker {
        let this = this.as_ptr() as *mut SmallVec_Tracker__2_;
        return (*this).d_.offset(((*this).n_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const SmallVec_Tracker__2_;
        return (*this).n_;
    }
    pub unsafe fn inlined(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const SmallVec_Tracker__2_;
        return !(SmallVec_Tracker__2_::heap(LvalueRef::bind(this)));
    }
    pub unsafe fn emplace_back_6_int_ref(
        this: LvalueRef<Self>,
        a: LvalueRef<i32>,
    ) -> LvalueRef<Tracker> {
        let this = this.as_ptr() as *mut SmallVec_Tracker__2_;
        let a = a.as_ptr() as *mut i32;
        if ((*this).n_) == ((*this).c_) {
            SmallVec_Tracker__2_::grow(LvalueRef::bind(this));
        }
        return LvalueRef::bind(
            &mut (*{
                let __p: *mut Tracker = ((*this).d_.offset(((*this).n_.postfix_inc()) as isize)
                    as *mut ::libc::c_void)
                    .cast();
                Tracker::constructor_1(__p, *a);
                __p
            }),
        );
    }
}
impl Destructible for SmallVec_Tracker__2_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut SmallVec_Tracker__2_;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).n_) {
                'for_body: {
                    <Tracker as Destructible>::destroy(LvalueRef::bind(
                        &raw mut (*(*this).d_.offset((i) as isize)),
                    ));
                }
                i.prefix_inc();
            }
        }
        if SmallVec_Tracker__2_::heap(LvalueRef::bind((this).cast_const())) {
            c_free((*this).d_ as *mut ::libc::c_void);
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct SList_std_basic_string_char___Node { pub v : Vec<libc::c_char> , pub next : std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ , }
impl SList_std_basic_string_char___Node {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<SList_std_basic_string_char___Node>,
    ) {
        let _a0 = _a0.as_ptr() as *mut SList_std_basic_string_char___Node;
        (&raw mut (*this).v).write(std::mem::replace(&mut (*_a0).v, vec![0]));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(&raw mut (*this).next, RvalueRef::bind(& mut ( * _a0 ) . next )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).next));
            }
        });
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).v).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).v));
            }
        });
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1(&raw mut (*this).next) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).next));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct SList_std_basic_string_char___iterator {
    p_: *mut SList_std_basic_string_char___Node,
}
impl SList_std_basic_string_char___iterator {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut SList_std_basic_string_char___Node) {
        (&raw mut (*this).p_).write(p);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr() as *const SList_std_basic_string_char___iterator;
        return LvalueRef::bind(&mut (*(*this).p_).v);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr() as *const SList_std_basic_string_char___iterator;
        return &mut (*(*this).p_).v as *mut Vec<libc::c_char>;
    }
    pub unsafe fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<SList_std_basic_string_char___iterator> {
        let this = this.as_ptr() as *mut SList_std_basic_string_char___iterator;
        ( * this ) . p_ = std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::get ( LvalueRef::bind(&raw const ( * ( * this ) . p_ ) . next ) , ) ;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<SList_std_basic_string_char___iterator>>,
    ) -> bool {
        let this = this.as_ptr() as *const SList_std_basic_string_char___iterator;
        let o = o.as_ptr() as *const SList_std_basic_string_char___iterator;
        return ((*this).p_) == ((*o).p_);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<SList_std_basic_string_char___iterator>>,
    ) -> bool {
        let this = this.as_ptr() as *const SList_std_basic_string_char___iterator;
        let o = o.as_ptr() as *const SList_std_basic_string_char___iterator;
        return !(SList_std_basic_string_char___iterator::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(o),
        ));
    }
}
impl IteratorTraits for SList_std_basic_string_char___iterator {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct SList_std_basic_string_char__std_char_traits_char___std_allocator_char___ { h_ : std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ , n_ : usize , }
impl SList_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn push(this: LvalueRef<Self>, v: ParameterObject<Vec<libc::c_char>>) {
        let v = v.as_ptr() as *mut Vec<libc::c_char>;
        let this = this.as_ptr()
            as *mut SList_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        {
            temporary!(__tmp_3: SList_std_basic_string_char___Node = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_2, {
                    temporary!(__tmp_3, {
                        (&raw mut (*&raw mut __tmp_3).v)
                            .write(std::mem::replace(&mut (*v), vec![0]));
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = &raw mut (*&raw mut __tmp_3).v;
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.add(0),
                                ));
                            }
                        });
                        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(&raw mut (*&raw mut __tmp_3).next, RvalueRef::bind(& mut ( * this ) . h_ )) ;
                        let _unwind = ::libcc2rs::UnwindGuard::new({
                            let __field = &raw mut (*&raw mut __tmp_3).next;
                            move || {
                                Destructible::destroy(ReferenceBinding::bind_lvalue(
                                    __field.add(0),
                                ));
                            }
                        });
                    });
                    make_unique_11(&raw mut __tmp_2, RvalueRef::bind(&mut __tmp_3))
                });
                assign!((*this).h_ = RvalueRef(__tmp_2))
            }
        };
        (*this).n_.prefix_inc();
    }
    pub unsafe fn reverse(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut SList_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        object!(r, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1());
        'loop_: while std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::to_bool ( LvalueRef::bind(&raw const ( * this ) . h_ ) , ) { object!(n, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(RvalueRef::bind(& mut ( * std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . h_ ) , ) ) . next ))); ;
;
assign!(( * std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__ :: operator_arrow ( LvalueRef::bind(&raw const ( * this ) . h_ ) , ) ) . next  = RvalueRef(r )) ;
assign!(r  = RvalueRef(( * this ) . h_ )) ;
assign!(( * this ) . h_  = RvalueRef(n )) ;
}
        assign!((*this).h_ = RvalueRef(r));
    }
    pub unsafe fn begin(this: LvalueRef<Self>) -> SList_std_basic_string_char___iterator {
        let this = this.as_ptr()
            as *mut SList_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return {
            let mut __v: SList_std_basic_string_char___iterator = ZeroInitialization::zero_init();
            SList_std_basic_string_char___iterator::constructor_1(&raw mut __v, std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::get ( LvalueRef::bind(&raw const ( * this ) . h_ ) , ) ) ;
            __v
        };
    }
    pub unsafe fn end(this: LvalueRef<Self>) -> SList_std_basic_string_char___iterator {
        let this = this.as_ptr()
            as *mut SList_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        return {
            let mut __v: SList_std_basic_string_char___iterator = ZeroInitialization::zero_init();
            SList_std_basic_string_char___iterator::constructor_1(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: RvalueRef<SList_std_basic_string_char__std_char_traits_char___std_allocator_char___>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut SList_std_basic_string_char__std_char_traits_char___std_allocator_char___;
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::constructor_6(&raw mut (*this).h_, RvalueRef::bind(& mut ( * _a0 ) . h_ )) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).h_));
            }
        });
        (&raw mut (*this).n_).write((*_a0).n_);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__std_default_delete_SList_std_basic_string_char__std_char_traits_char___std_allocator_char____Node__::construct_1(&raw mut (*this).h_) ;
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).h_));
            }
        });
        (&raw mut (*this).n_).write(0_usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TypeList_int_ref__char_ref_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct TypeList_int__char_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Map_TypeList_int_ref__char_ref___std_remove_reference_ {
    __empty: EmptyObject,
}
pub unsafe fn eachImpl_15(
    t: RvalueRef<std_tuple_int__const_char_ptr__double__char_>,
    f: RvalueRef<FnPtr<Generic>>,
    mut _a2: std_integer_sequence_unsigned_long__0__1__2__3_,
) {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(usize, LvalueRef<Const<i32>>)>(3).call(
            0_u64 as usize,
            LvalueRef::bind((get_8(LvalueRef::bind(t))).as_ptr() as *mut i32),
        );
        {
            (*f).spec::<fn(usize, LvalueRef<Const<*const libc::c_char>>)>(2)
                .call(
                    1_u64 as usize,
                    LvalueRef::bind(
                        (get_7(LvalueRef::bind(t))).as_ptr() as *mut *const libc::c_char
                    ),
                );
            {
                (*f).spec::<fn(usize, LvalueRef<Const<f64>>)>(1).call(
                    2_u64 as usize,
                    LvalueRef::bind((get_6(LvalueRef::bind(t))).as_ptr() as *mut f64),
                );
                (*f).spec::<fn(usize, LvalueRef<Const<libc::c_char>>)>(0)
                    .call(
                        3_u64 as usize,
                        LvalueRef::bind((get_5(LvalueRef::bind(t))).as_ptr() as *mut libc::c_char),
                    )
            }
        }
    };
}
pub unsafe fn each_16(
    t: RvalueRef<std_tuple_int__const_char_ptr__double__char_>,
    f: RvalueRef<FnPtr<Generic>>,
) {
    let t = t.as_ptr() as *mut std_tuple_int__const_char_ptr__double__char_;
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    eachImpl_15(
        RvalueRef::bind(t),
        RvalueRef::bind(f),
        <std_integer_sequence_unsigned_long__0__1__2__3_>::default(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct Tracker {
    pub v: i32,
}
impl Tracker {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Tracker>>) {
        let o = o.as_ptr() as *const Tracker;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_inc();
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Tracker>) {
        let o = o.as_ptr() as *mut Tracker;
        (&raw mut (*this).v).write({
            temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_4 = -1_i32);
                exchange_18(LvalueRef::bind(&mut (*o).v), RvalueRef::bind(&mut __tmp_4))
            }
        });
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_inc();
    }
    pub unsafe fn copy_assign(
        this: LvalueRef<Self>,
        o: ParameterObject<Tracker>,
    ) -> LvalueRef<Tracker> {
        let o = o.as_ptr() as *mut Tracker;
        let this = this.as_ptr() as *mut Tracker;
        swap((&mut (*this).v).bind_lvalue(), (&mut (*o).v).bind_lvalue());
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Tracker {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Tracker;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_17)).prefix_dec();
    }
}
impl CopyAssignable for Tracker {
    unsafe fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(
            __o,
            Tracker::constructor_2(LvalueRef::bind(src.as_ptr() as *const Tracker))
        );
        Tracker::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
impl MoveAssignable for Tracker {
    unsafe fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            Tracker::constructor_3(RvalueRef::bind(src.as_ptr() as *mut Tracker))
        );
        Tracker::copy_assign(this, ParameterObject::bind(&raw mut __o));
        this
    }
}
pub static mut live_17: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn operator_add_19(
    __return: *mut BigInt,
    a: LvalueRef<Const<BigInt>>,
    b: LvalueRef<Const<BigInt>>,
) {
    let a = a.as_ptr() as *const BigInt;
    let b = b.as_ptr() as *const BigInt;
    let r: *mut BigInt = __return as *mut BigInt;
    BigInt::constructor_1(__return, 0_u64);
    let _returned_r = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    CxxVector::clear((&mut (*r).d_).bind_lvalue());
    let mut c: u64 = 0_u64;
    {
        let mut i: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_6: u64 = ZeroInitialization::zero_init());
            temporary!(__tmp_8: u64 = ZeroInitialization::zero_init());
            ((i) < ((*match (
                temporary!(__tmp_6 = (((*a).d_).size()) as u64) as *const u64,
                temporary!(__tmp_8 = (((*b).d_).size()) as u64) as *const u64,
            ) {
                (__tmp_5, __tmp_7) => {
                    let __a: *const _ = __tmp_5;
                    let __b: *const _ = __tmp_7;
                    if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const())
                    {
                        __b
                    } else {
                        __a
                    }
                }
            }) as usize))
                || (c != 0)
        } {
            'for_body: {
                if (i) < (((*a).d_).size()) {
                    c = (c).wrapping_add((*((*a).d_).element(i)) as u64);
                }
                if (i) < (((*b).d_).size()) {
                    c = (c).wrapping_add((*((*b).d_).element(i)) as u64);
                }
                CxxVector::push_back(
                    (&mut (*r).d_).bind_lvalue(),
                    ((c).wrapping_rem(1000000000_u64)) as u32,
                );
                c = (c).wrapping_div(1000000000_u64);
            }
            i.prefix_inc();
        }
    }
    _returned_r.release();
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct BigInt {
    d_: CxxVector<u32>,
}
impl BigInt {
    unsafe fn trim(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut BigInt;
        'loop_: while ((((*this).d_).size()) > (1_usize)) && (!((*((*this).d_).back()) != 0)) {
            CxxVector::pop_back((&mut (*this).d_).bind_lvalue());
        }
    }
    pub unsafe fn constructor_1(this: *mut Self, mut v: u64) {
        Constructor::construct(&raw mut (*this).d_, ());
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).d_));
            }
        });
        let mut __do_while = true;
        'loop_: while __do_while || (v != 0) {
            __do_while = false;
            CxxVector::push_back(
                (&mut (*this).d_).bind_lvalue(),
                ((v).wrapping_rem(1000000000_u64)) as u32,
            );
            v = (v).wrapping_div(1000000000_u64);
        }
    }
    pub unsafe fn operator_mul_assign(this: LvalueRef<Self>, mut m: u32) -> LvalueRef<BigInt> {
        let this = this.as_ptr() as *mut BigInt;
        let mut c: u64 = 0_u64;
        {
            let mut __begin1: RandomAccessIterator<u32> = ((*this).d_).begin();
            let mut __end1: RandomAccessIterator<u32> = ((*this).d_).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let x: *mut u32 = &mut (*((Indirection::indirection(
                    (&mut __begin1).bind_lvalue_const(),
                ))
                .as_ptr() as *mut u32));
                c = (c).wrapping_add(((*x) as u64).wrapping_mul(m as u64));
                (*x) = ((c).wrapping_rem(1000000000_u64)) as u32;
                c = (c).wrapping_div(1000000000_u64);
            }
        }
        if c != 0 {
            CxxVector::push_back((&mut (*this).d_).bind_lvalue(), c as u32);
        }
        BigInt::trim(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn str(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const BigInt;
        let mut s: Vec<libc::c_char> =
            u32::format_into(*((*this).d_).back(), &mut std::fmt::NumBuffer::new())
                .bytes()
                .map(|__b| __b as libc::c_char)
                .chain([0])
                .collect::<Vec<_>>();
        let _dtor_s = DestroyGuard::new(&raw mut s);
        {
            let mut it : std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ = next_20 ( vector_rbegin_21 ( LvalueRef ::bind ( & ( * this ) . d_ ) , ) , 1_i64 , ) ;
            'loop_: while {
                temporary!(__tmp_9: std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ = ZeroInitialization::zero_init());
                !({
                    let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  = & it ;
                    temporary!(__tmp_9 = vector_rend_22(LvalueRef::bind(&(*this).d_),));
                    operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
                })
            } {
                'for_body: {
                    let mut p : Vec<libc::c_char> = u32::format_into(   * ((std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *const u32 )    , &mut std::fmt::NumBuffer::new()).bytes().map(|__b| __b as libc::c_char).chain([0]).collect::<Vec<_>>() ;
                    let _dtor_p = DestroyGuard::new(&raw mut p);
                    {
                        temporary!(__tmp_11: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
                        {
                            (s).append_chars(
                                (*temporary!(
                                    __tmp_10 = {
                                        let mut __s = {
                                            let mut __v: Vec<libc::c_char> =
                                                ZeroInitialization::zero_init();
                                            {
                                                temporary!(__tmp_11 = CxxAllocator::zero_init());
                                                throwing_basic_string_construct_23(
                                                    &raw mut __v,
                                                    (9_usize).wrapping_sub((p).len() - 1),
                                                    '0' as libc::c_char,
                                                    LvalueRef::bind(&mut __tmp_11),
                                                )
                                            };
                                            __v
                                        };
                                        __s.append_chars((p).chars());
                                        __s
                                    }
                                ))
                                .chars(),
                            );
                        }
                    };
                }
                std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
            }
        }
        __return.write(std::mem::replace(&mut s, vec![0]));
        return;
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<BigInt>) {
        let _a0 = _a0.as_ptr() as *mut BigInt;
        Constructor::construct(&raw mut (*this).d_, ((&mut (*_a0).d_).bind_rvalue(),));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).d_));
            }
        });
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Guard {
    pub n: *const libc::c_char,
}
impl Guard {
    pub unsafe fn constructor_1(this: *mut Self, mut n: *const libc::c_char) {
        (&raw mut (*this).n).write(n);
    }
}
impl Destructible for Guard {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_ptr() as *mut Guard;
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put('~' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put_c_str(((*this).n) as *const libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            }
        };
    }
}
pub unsafe fn risky_24(mut d: i32) -> i32 {
    object!(g, Guard::constructor_1(c"risky".as_ptr()));
    if (d) == (0) {
        ::libcc2rs::throw_unsafe(
            {
                let __p: *mut std_out_of_range =
                    Box::leak(Box::new(<std_out_of_range>::zero_init()));
                std_out_of_range::constructor_2(__p, c"deep".as_ptr());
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
    match ::libcc2rs::catch::<i32>(&["St11logic_error"], || unsafe {
        object!(h, Guard::constructor_1(c"inner".as_ptr()));
        return ::libcc2rs::Flow::Return((risky_24((d) - (1))) + (1));
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Ok(::libcc2rs::Flow::Return(__value)) => {
            return __value;
        }
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<*mut std_logic_error>("St11logic_error") {
                let e: *const std_logic_error = __thrown;
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put('c' as libc::c_char);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(d);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    }
                };
                if (d) < (2) {
                    ::libcc2rs::rethrow();
                }
                return (d) * (10);
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        object!(v, SmallVec_Tracker__2_::constructor_1());
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (5) {
                'for_body: {
                    SmallVec_Tracker__2_::emplace_back_6_int_ref(
                        LvalueRef::bind(&raw mut v),
                        LvalueRef::bind(&mut i),
                    );
                }
                i.prefix_inc();
            }
        }
        let mut s: i32 = 0;
        {
            let mut __begin1: *mut Tracker =
                SmallVec_Tracker__2_::begin(LvalueRef::bind(&raw mut v));
            let mut __end1: *mut Tracker = SmallVec_Tracker__2_::end(LvalueRef::bind(&raw mut v));
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let t: *mut Tracker = &mut (*__begin1);
                s += (*t).v;
            }
        }
        {
            {
                match (match ({
                    (*libcc2rs::cout_unsafe()).put(s);
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream,)
                {
                    (__tmp_13,) => {
                        (*__tmp_13)
                            .put(SmallVec_Tracker__2_::size(LvalueRef::bind(&raw const v)) as u64);
                        &raw mut (*__tmp_13)
                    }
                } as *mut Stream,)
                {
                    (__tmp_12,) => {
                        (*__tmp_12)
                            .put(SmallVec_Tracker__2_::inlined(LvalueRef::bind(&raw const v)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe())
                        .put(*std::cell::LazyCell::force_mut(&mut *&raw mut live_17));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(*std::cell::LazyCell::force_mut(&mut *&raw mut live_17));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        l,
        SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1()
    );
    {
        temporary!(__tmp_15: [ *const libc::c_char ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_14: CxxInitializerList<*const libc::c_char> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<*const libc::c_char> = temporary!(
            __tmp_14 = CxxInitializerList::new(
                temporary!(__tmp_15 = [c"c".as_ptr(), c"b".as_ptr(), c"a".as_ptr(),])
                    as *const *const libc::c_char,
                3
            )
        );
        let mut __begin1: *const *const libc::c_char = (*__range1).begin();
        let mut __end1: *const *const libc::c_char = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut s: *const libc::c_char = *__begin1;
            {
                temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_16 = std::slice::from_raw_parts(
                            s,
                            (0..).take_while(|&i| *(s).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    );
                    SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::push(
                        LvalueRef::bind(&raw mut l),
                        ParameterObject::bind(&mut __tmp_16),
                    )
                }
            };
        }
    }
    SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::reverse(
        LvalueRef::bind(&raw mut l),
    );
    {
        let mut __begin1: SList_std_basic_string_char___iterator =
            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                LvalueRef::bind(&raw mut l),
            );
        let mut __end1: SList_std_basic_string_char___iterator =
            SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                LvalueRef::bind(&raw mut l),
            );
        'loop_: while SList_std_basic_string_char___iterator::operator_ne(
            LvalueRef::bind(&raw const __begin1),
            LvalueRef::bind(&__end1),
        ) {
            'for_body: {
                let s: *mut Vec<libc::c_char> =
                    &mut (*((SList_std_basic_string_char___iterator::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *mut Vec<libc::c_char>));
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*s)));
                };
            }
            SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    {
        temporary!(__tmp_20: SList_std_basic_string_char___iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_21: SList_std_basic_string_char___iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_22: SList_std_basic_string_char___iterator = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_19 = {
                    ({
                        let _first: SList_std_basic_string_char___iterator  = SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw mut l ) , ) ;
                        let _last: SList_std_basic_string_char___iterator  = SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw mut l ) , ) ;
                        distance_25(_first, _last)
                    }) as i64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_19);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_18,) => {
                    (  * __tmp_18   ).put(     { let __object = & ( * (temporary!(__tmp_20 =   { let _first: SList_std_basic_string_char___iterator  = SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw mut l ) , ) ; let _last: SList_std_basic_string_char___iterator  = SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw mut l ) , ) ; find_26 ( _first , _last , & std::mem::transmute(*b"b\0") , ) }   ) ) ) ; temporary!(__tmp_21 = SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw mut l ) , ) ); SList_std_basic_string_char___iterator :: operator_ne ( LvalueRef::bind(__object) , LvalueRef ::bind ( & mut __tmp_21 ) , ) }      );
                    &raw mut (*__tmp_18)
                }
            } as *mut Stream,)
            {
                (__tmp_17,) => {
                    (  * __tmp_17   ).put(   (  (  * ( SList_std_basic_string_char___iterator :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_22 = next_27 ( SList_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw mut l ) , ) , 1_isize , ) ) ) ) ) , ) ) .cast_const()   ).len() - 1  ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    const _: () = assert!(
        true,
        "std::is_same_v<Map<TypeList<int &, char &>, std::remove_reference>::type,\n                     TypeList<int, char>>"
    );;
    {
        temporary!(__tmp_24: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_25: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_26: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_23: std_tuple_int__const_char_ptr__double__char_ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: FnPtr<Generic> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_23 = {
                    temporary!(__tmp_24 = 1);
                    temporary!(__tmp_25 = 3.5_f64);
                    temporary!(__tmp_26 = 'c' as libc::c_char);
                    make_tuple_9(
                        RvalueRef::bind(&mut __tmp_24),
                        &std::mem::transmute(*b"two\0"),
                        RvalueRef::bind(&mut __tmp_25),
                        RvalueRef::bind(&mut __tmp_26),
                    )
                }
            );
            temporary!(
                __tmp_27 = lambda!(
                    Generic,
                    {},
                    |mut i: usize, x: LvalueRef<Const<libc::c_char>>| {
                        let x = x.as_ptr() as *const libc::c_char;
                        {
                            {
                                {
                                    {
                                        (*libcc2rs::cout_unsafe()).put(i as u64);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put('=' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(*x);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<f64>>| {
                        let x = x.as_ptr() as *const f64;
                        {
                            {
                                {
                                    {
                                        (*libcc2rs::cout_unsafe()).put(i as u64);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put('=' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(*x);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<*const libc::c_char>>| {
                        let x = x.as_ptr() as *const *const libc::c_char;
                        {
                            {
                                {
                                    {
                                        (*libcc2rs::cout_unsafe()).put(i as u64);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put('=' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe())
                                        .put_c_str((*x) as *const libc::c_char);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                            }
                        };
                    },
                    |mut i: usize, x: LvalueRef<Const<i32>>| {
                        let x = x.as_ptr() as *const i32;
                        {
                            {
                                {
                                    {
                                        (*libcc2rs::cout_unsafe()).put(i as u64);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put('=' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put(*x);
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                            }
                        };
                    }
                )
            );
            each_16(
                RvalueRef::bind(&mut __tmp_23),
                RvalueRef::bind(&mut __tmp_27),
            )
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    object!(f, BigInt::constructor_1(1_u64));
    object!(a, BigInt::constructor_1(0_u64));
    object!(b, BigInt::constructor_1(1_u64));
    {
        let mut i: i32 = 2;
        'loop_: while (i) <= (30) {
            'for_body: {
                BigInt::operator_mul_assign(LvalueRef::bind(&raw mut f), i as u32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (100) {
            'for_body: {
                object!(c, BigInt, |c| ({
                    let _a: *const BigInt = &a;
                    operator_add_19(c, LvalueRef::bind(_a), LvalueRef::bind(&b))
                }));
                assign!(a = RvalueRef(b));
                assign!(b = RvalueRef(c));
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_29: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ({
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                        &(*temporary!(
                            __tmp_29,
                            BigInt::str(LvalueRef::bind(&raw const f), &raw mut __tmp_29,)
                        )),
                    ));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_28,) => {
                    (*__tmp_28).put_str(&string_bytes(
                        &(*temporary!(
                            __tmp_30,
                            BigInt::str(LvalueRef::bind(&raw const a), &raw mut __tmp_30,)
                        )),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    {
        {
            let mut __tmp_31 = { risky_24(3) };
            (*libcc2rs::cout_unsafe()).put(__tmp_31);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(tv, CxxVector<Tracker>, |tv| {
        temporary!(__tmp_32: Tracker = ZeroInitialization::zero_init());
        Constructor::construct(
            tv,
            (
                3_usize,
                (temporary!(__tmp_32, Tracker::constructor_1(&raw mut __tmp_32, 4)))
                    .bind_lvalue_const(),
            ),
        )
    });
    {
        temporary!(__tmp_34: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: Tracker = ZeroInitialization::zero_init());
        CxxVector::insert(
            (&mut tv).bind_lvalue(),
            (temporary!(
                __tmp_33,
                Constructor::construct(
                    &raw mut __tmp_33,
                    ((temporary!(
                        __tmp_34,
                        Addition::addition(
                            &raw mut __tmp_34,
                            (&mut ((tv).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_35, Tracker::constructor_1(&raw mut __tmp_35, 8))).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_36: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        CxxVector::erase(
            (&mut tv).bind_lvalue(),
            (temporary!(
                __tmp_36,
                Constructor::construct(
                    &raw mut __tmp_36,
                    ((&mut ((tv).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_37: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_37 = (tv).begin());
            temporary!(__tmp_38 = (tv).end());
            sort_28(
                ParameterObject::bind(&mut __tmp_37),
                ParameterObject::bind(&mut __tmp_38),
                lambda!(
                    Generic,
                    {},
                    |x: LvalueRef<Tracker>, y: LvalueRef<Tracker>| -> bool {
                        let x = x.as_ptr() as *mut Tracker;
                        let y = y.as_ptr() as *mut Tracker;
                        return ((*x).v) > ((*y).v);
                    },
                    |x: LvalueRef<Tracker>, y: LvalueRef<Const<Tracker>>| -> bool {
                        let x = x.as_ptr() as *mut Tracker;
                        let y = y.as_ptr() as *const Tracker;
                        return ((*x).v) > ((*y).v);
                    },
                    |x: LvalueRef<Const<Tracker>>, y: LvalueRef<Tracker>| -> bool {
                        let x = x.as_ptr() as *const Tracker;
                        let y = y.as_ptr() as *mut Tracker;
                        return ((*x).v) > ((*y).v);
                    },
                    |x: LvalueRef<Const<Tracker>>, y: LvalueRef<Const<Tracker>>| -> bool {
                        let x = x.as_ptr() as *const Tracker;
                        let y = y.as_ptr() as *const Tracker;
                        return ((*x).v) > ((*y).v);
                    }
                ),
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<Tracker> = (tv).begin();
        let mut __end1: RandomAccessIterator<Tracker> = (tv).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let t: *mut Tracker =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Tracker));
            {
                (*libcc2rs::cout_unsafe()).put((*t).v);
            };
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put(*std::cell::LazyCell::force_mut(&mut *&raw mut live_17));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
pub unsafe fn advance_by_29(
    it: LvalueRef<SList_std_basic_string_char___iterator>,
    mut n: i64,
    mut _a2: InputIteratorTag,
) {
    let it = it.as_ptr() as *mut SList_std_basic_string_char___iterator;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(&raw mut (*it)));
        }
        n.prefix_dec();
    }
}
pub unsafe fn advance_by_30(
    it: LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it =  it.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ;
    std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ :: operator_add_assign ( LvalueRef::bind(&raw mut ( * it ) ) , n , ) ;
}
pub unsafe fn advance_31(
    it: LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ >,
    mut n: i64,
) {
    let it =  it.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  ;
    advance_by_30(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_32(it: LvalueRef<SList_std_basic_string_char___iterator>, mut n: i64) {
    let it = it.as_ptr() as *mut SList_std_basic_string_char___iterator;
    advance_by_29(LvalueRef::bind(it), n, InputIteratorTag);
}
pub unsafe fn distance_between_33(
    mut first: SList_std_basic_string_char___iterator,
    mut last: SList_std_basic_string_char___iterator,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while SList_std_basic_string_char___iterator::operator_ne(
        LvalueRef::bind(&raw const first),
        LvalueRef::bind(&last),
    ) {
        'for_body: {
            n.prefix_inc();
        }
        SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(&raw mut first));
    }
    return n;
}
pub unsafe fn distance_25(
    mut first: SList_std_basic_string_char___iterator,
    mut last: SList_std_basic_string_char___iterator,
) -> isize {
    return distance_between_33(first, last, InputIteratorTag);
}pub unsafe fn next_20 ( mut it : std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____ , mut n : i64 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    advance_31(LvalueRef::bind(&mut it), n);
    return it.clone();
}
pub unsafe fn next_27(
    mut it: SList_std_basic_string_char___iterator,
    mut n: isize,
) -> SList_std_basic_string_char___iterator {
    advance_32(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn find_26(
    mut first: SList_std_basic_string_char___iterator,
    mut last: SList_std_basic_string_char___iterator,
    value: *const [libc::c_char; 2],
) -> SList_std_basic_string_char___iterator {
    'loop_: while (SList_std_basic_string_char___iterator::operator_ne(
        LvalueRef::bind(&raw const first),
        LvalueRef::bind(&last),
    )) && (!(match (
        ((SList_std_basic_string_char___iterator::operator_deref(LvalueRef::bind(&raw const first)))
            .as_ptr() as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
        { (*value).as_ptr() },
    ) {
        (__tmp_39, mut __tmp_40) => {
            (*__tmp_39) == {
                std::slice::from_raw_parts(
                    __tmp_40,
                    (0..).take_while(|&i| *(__tmp_40).add(i) != 0).count() + 1,
                )
                .to_vec()
            }
        }
    })) {
        SList_std_basic_string_char___iterator::operator_inc_4(LvalueRef::bind(&raw mut first));
    }
    return first;
}
pub unsafe fn sort_28(
    first: ParameterObject<RandomAccessIterator<Tracker>>,
    last: ParameterObject<RandomAccessIterator<Tracker>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Tracker>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Tracker>;
    {
        temporary!(__tmp_41: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_41,
                Constructor::construct(&raw mut __tmp_41, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_42,
                Constructor::construct(&raw mut __tmp_42, ((last).bind_lvalue_const(),))
            );
            stable_sort_generic_34(
                ParameterObject::bind(&mut __tmp_41),
                ParameterObject::bind(&mut __tmp_42),
                comp.copy_from(),
            )
        }
    };
}
pub unsafe fn stable_sort_generic_34(
    first: ParameterObject<RandomAccessIterator<Tracker>>,
    last: ParameterObject<RandomAccessIterator<Tracker>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Tracker>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Tracker>;
    {
        temporary!(__tmp_43: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<Tracker> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_43,
                Constructor::construct(&raw mut __tmp_43, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_44,
                Constructor::construct(&raw mut __tmp_44, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (lambda!(
                {
                    let comp: *mut FnPtr<Generic> = &mut comp;
                },
                |a: LvalueRef<Const<Tracker>>, b: LvalueRef<Const<Tracker>>| -> bool {
                    let a = a.as_ptr() as *const Tracker;
                    let b = b.as_ptr() as *const Tracker;
                    return (*comp)
                        .spec::<fn(LvalueRef<Const<Tracker>>, LvalueRef<Const<Tracker>>) -> bool>(3)
                        .call(LvalueRef::bind(a), LvalueRef::bind(b));
                }
            )))
                .bind_parameter_object(),
        )
    };
}
pub unsafe fn current_new_handler_35() -> LvalueRef<Option<unsafe fn()>> {
    return LvalueRef::bind(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut handler_36)));
}
pub unsafe fn get_new_handler_37() -> Option<unsafe fn()> {
    let _noexcept = ::libcc2rs::NoExcept::new();
    return *((current_new_handler_35()).as_ptr() as *mut Option<unsafe fn()>);
}
pub unsafe fn exchange_18(object: LvalueRef<i32>, value: RvalueRef<i32>) -> i32 {
    let object = object.as_ptr() as *mut i32;
    let value = value.as_ptr() as *mut i32;
    let mut old: i32 = *object;
    (*object) = *value;
    return old;
}
static mut handler_36: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn throwing_allocator_allocate_38(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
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
        throwing___throw_bad_alloc_39();
    }
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing_allocator_allocate_40(
    self_: LvalueRef<CxxAllocator<Tracker>>,
    mut n: usize,
) -> *mut Tracker {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Tracker>;
    if (n)
        > ((9223372036854775807_usize as u64).wrapping_div(::std::mem::size_of::<Tracker>() as u64)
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
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<Tracker>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_39();
    }
    return <CxxAllocator<Tracker> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn throwing___throw_length_error_41(mut what: *const libc::c_char) {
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
pub unsafe fn throwing___throw_bad_alloc_39() {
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
pub unsafe fn throwing_operator_New_12(mut size: usize) -> *mut ::libc::c_void {
    'loop_: while true {
        let mut p: *mut ::libc::c_void = if ((size) >> (47)) == (0_usize) {
            c_malloc(if (size) != (0_usize) { size } else { 1_usize })
        } else {
            std::ptr::null_mut()
        };
        if !((p).is_null()) {
            return p;
        }
        let mut handler: Option<unsafe fn()> = get_new_handler_37();
        if (handler).is_none() {
            throwing___throw_bad_alloc_39();
        }
        (handler).unwrap()();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn allocator_operator_EqualEqual_42(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<u32>;
    return true;
}
pub unsafe fn check_memory_of_string_43(mut n: usize) {
    if (n)
        > ((((1_usize) << (47)) as u64).wrapping_div(::std::mem::size_of::<libc::c_char>() as u64)
            as usize)
    {
        throwing___throw_bad_alloc_39();
    }
}
pub unsafe fn throwing_basic_string_construct_23(
    __return: *mut Vec<libc::c_char>,
    mut n: usize,
    mut c: libc::c_char,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
    if (n)
        >= ((9223372036854775807_usize as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize)
    {
        throwing___throw_length_error_41(c"basic_string::_M_create".as_ptr());
    }
    check_memory_of_string_43(n);
    __return.write(
        vec![c; (n) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    );
    return;
}pub unsafe fn vector_rbegin_21 ( self_: LvalueRef<Const<CxxVector<u32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    let self_ = self_.as_ptr() as *const CxxVector<u32>;
    {
        temporary!(__tmp_45: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_45 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}pub unsafe fn vector_rend_22 ( self_: LvalueRef<Const<CxxVector<u32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____{
    let self_ = self_.as_ptr() as *const CxxVector<u32>;
    {
        temporary!(__tmp_46: RandomAccessIterator<u32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_unsigned_int_ptr__std_vector_unsigned_int__std_allocator_unsigned_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_46 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Tracker {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Tracker::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Tracker {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Tracker::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl CopyAssignable for std_tuple_int__const_char_ptr__double__char_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr__double__char_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int__const_char_ptr__double__char_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int__const_char_ptr__double__char_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const live_17);
}
