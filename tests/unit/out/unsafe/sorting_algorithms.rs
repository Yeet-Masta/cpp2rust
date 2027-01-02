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
pub struct std_compare_three_way {
    __empty: EmptyObject,
}
impl std_compare_three_way {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
        u_: LvalueRef<Vec<libc::c_char>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_compare_three_way;
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        let u_ = u_.as_ptr() as *mut Vec<libc::c_char>;
        {
            return StrongOrdering::from((*t_).compare_chars((*u_).chars()));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.as_ptr() as *const std_compare_three_way;
        let t_ = t_.as_ptr() as *mut i32;
        let u_ = u_.as_ptr() as *mut i32;
        {
            return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(*t_), &(*u_)));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    container_: *mut CxxVector<Vec<libc::c_char>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container =  container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ; CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_lvalue_const()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back(((*this).container_).bind_lvalue(), *value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}pub unsafe fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let container = container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
pub unsafe fn back_inserter_1(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_ptr() as *mut CxxVector<i32>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    base_: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; object!(position,  RandomAccessIterator<Vec<libc::c_char>>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : i64 , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; SubtractionAssignment::subtraction_assignment((& mut ( * this ) . base_ ).bind_lvalue(), (&(  n as isize   )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<i32>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        object!(position, RandomAccessIterator<i32>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut i32)),
        );
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : i64 , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        SubtractionAssignment::subtraction_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>>  ,  temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn operator_sub_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_9, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_9 , ) ) as *const RandomAccessIterator<i32>  ,  temporary!(__tmp_11, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_11 , ) ) as *const RandomAccessIterator<i32>  ,) { (__tmp_8, __tmp_10,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_8 ).bind_lvalue_const(), (__tmp_10 ).bind_lvalue_const()); __r} } }
    };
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: EmptyObject,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        let b = b.as_ptr() as *mut Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_const_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_void_;
        let a = a.as_ptr() as *mut i32;
        let b = b.as_ptr() as *mut i32;
        return (*a) == (*b);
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
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        let b = b.as_ptr() as *mut Vec<libc::c_char>;
        return libcc2rs::is_lt(StrongOrdering::from((*a).compare_chars((*b).chars())));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_void_;
        let a = a.as_ptr() as *mut i32;
        let b = b.as_ptr() as *mut i32;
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}pub unsafe fn __cpp2rust_new_node_6 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_2_1(__p,   * args_1   , LvalueRef::bind(args_2 )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args_1: RvalueRef<std___cpp2rust_mapped>,
    args_2: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i64)>;
    let args_1 = args_1.as_ptr() as *mut std___cpp2rust_mapped;
    let args_2 = args_2.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_2_1(
                __p,
                *args_1,
                LvalueRef::bind(args_2),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_8 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)> >>, args: LvalueRef<(Vec<libc::c_char>, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_1_2(__p, LvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __cpp2rust_new_node_9 ( allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)> >>, args: RvalueRef<(Vec<libc::c_char>, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__{
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::zero_init()));
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_1_3(__p, RvalueRef::bind(args )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args: LvalueRef<(i32, i64)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i64)>;
    let args = args.as_ptr() as *mut (i32, i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_2(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    args: RvalueRef<(i32, i64)>,
) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i64)>;
    let args = args.as_ptr() as *mut (i32, i64);
    {
        return {
            let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = Box::leak(
                Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__>::zero_init()),
            );
            std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_3(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_12(
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
    mut object : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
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
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    mut object: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i64)>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_14(
    __return: *mut CxxAllocator<(Vec<libc::c_char>, i64)>,
    allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_15(
    __return: *mut CxxAllocator<(i32, i64)>,
    allocator: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<(i32, i64)>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_17(
    a: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i64)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_18(
    a: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    let b = b.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_19(
    a: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
    b: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<(i32, i64)>;
    let b = b.as_ptr() as *const CxxAllocator<(i32, i64)>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_20(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i64)>>,
    other: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i64)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i64)>;
    let other = other.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i64)>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_21(
    allocator: LvalueRef<CxxAllocator<(i32, i64)>>,
    other: LvalueRef<CxxAllocator<(i32, i64)>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i64)>;
    let other = other.as_ptr() as *mut CxxAllocator<(i32, i64)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_22(
    allocator: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i64)>>,
    other: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i64)>;
    let other = other.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_23(
    allocator: LvalueRef<CxxAllocator<(i32, i64)>>,
    other: LvalueRef<Const<CxxAllocator<(i32, i64)>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(i32, i64)>;
    let other = other.as_ptr() as *const CxxAllocator<(i32, i64)>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_
{
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i64) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value =  value.as_ptr() as *const (Vec<libc::c_char>, i64)  ; return LvalueRef ::bind ( & (  * value   ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__long_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_map_int__long_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i64)>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const (i32, i64);
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , pub __allocator_ : *mut CxxAllocator<(Vec<libc::c_char>, i64)> , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(Vec<libc::c_char>, i64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = ( * this ) . __node_ ; __cpp2rust_delete_12 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
    pub __allocator_: *mut CxxAllocator<(i32, i64)>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<(i32, i64)> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<(i32, i64)>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = ( * this ) . __node_ ; __cpp2rust_delete_13 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long____ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___std_allocator_std_pair_const_int__long___ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i64) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i64)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct( &raw mut (*this).value , ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(Vec<libc::c_char>, i64) >, ) { let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i64)  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); move_keyed_pair( &raw mut (*this).value , (args ).bind_rvalue()) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let key =  key.as_ptr() as *const Vec<libc::c_char>  ; (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write((  * key   ).clone() ) ;
(&raw mut (*&raw mut (*this).value).1).write(0_i64 ) ;
} ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__
{
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (Vec<libc::c_char>, i64),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  ; (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); move_keyed_pair( &raw mut (*this).value , (& mut ( * _a0 ) . value ).bind_rvalue()) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<(i32, i64)>) {
        let args = args.as_ptr() as *mut (i32, i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct(&raw mut (*this).value, ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_1_3(this: *mut Self, args: RvalueRef<(i32, i64)>) {
        let args = args.as_ptr() as *mut (i32, i64);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        move_keyed_pair(&raw mut (*this).value, (args).bind_rvalue());
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write(*key);
            (&raw mut (*&raw mut (*this).value).1).write(0_i64);
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub __base: std___cpp2rust_hash_link,
    pub code: usize,
    pub value: (i32, i64),
}
pub unsafe fn __cpp2rust_next_bucket_count_25(mut n: usize) -> usize {
    if (n) < (14_usize) {
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut small_26))[n] as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while (count) > (0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_27))[(first).wrapping_add(half)]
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
        (*std::cell::LazyCell::force_mut(&mut *&raw mut primes_27))[first] as usize
    } else {
        (n) | (1_usize)
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i64) > { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  ; return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  ; ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  ; let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ =   * this   ;
;
;
( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i64) ; type Pointer = *mut (Vec<libc::c_char>, i64) ; type Reference = LvalueRef<(Vec<libc::c_char>, i64) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { fn default() -> Self { unsafe { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { __link_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_
{
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, i64) { let this =  this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  ; return (   &raw mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value as *mut (Vec<libc::c_char>, i64)   ) .cast_const() ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i64) ; type Pointer = *const (Vec<libc::c_char>, i64) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i64) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i64)> {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_hash_node_std_pair_const_int__long__,
                __base
            ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_;
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *mut (i32, i64);
    type Reference = LvalueRef<(i32, i64)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    pub __link_: *mut std___cpp2rust_hash_link,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (i32, i64) {
        let this =
            this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_;
        return (&raw mut (*(derived_ptr!(
            (*this).__link_,
            std___cpp2rust_hash_node_std_pair_const_int__long__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__))
            .value as *mut (i32, i64))
            .cast_const();
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *const (i32, i64);
    type Reference = LvalueRef<Const<(i32, i64)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_28(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_29(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_30(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  ;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_31(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_;
    let b = b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i64) ; type Pointer = *mut (Vec<libc::c_char>, i64) ; type Reference = LvalueRef<(Vec<libc::c_char>, i64) >; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ , pub __bucket_ : usize , pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i64) ; type Pointer = *const (Vec<libc::c_char>, i64) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i64) >>; type IteratorCategory = ForwardIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__long___false_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__long___false_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__long___false_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *mut (i32, i64);
    type Reference = LvalueRef<(i32, i64)>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_int__long___true_ {
    pub __base: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_,
    pub __bucket_: usize,
    pub __bucket_count_: usize,
}
impl std___cpp2rust_hash_local_iterator_std_pair_const_int__long___true_ {}
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_int__long___true_ {
    type DifferenceType = isize;
    type ValueType = (i32, i64);
    type Pointer = *const (i32, i64);
    type Reference = LvalueRef<Const<(i32, i64)>>;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: StringHash,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<(Vec<libc::c_char>, i64)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)> >>, ) { let hash =  hash.as_ptr() as *const StringHash  ; let equal =  equal.as_ptr() as *const std_equal_to_void_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_14 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn end_25 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn find_61 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(&raw mut __v,  base_ptr!(  { let _key: *const Vec<libc::c_char>  = key ; let _code: usize  = StringHash::hash( &( * key )  ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; __cpp2rust_delete_12 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_16 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_12: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = & position ; temporary!(__tmp_12 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i64) ) ) ) , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_25 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let mut code : usize = StringHash::hash( &( * ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___long__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_83_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_class_std_basic_string_char___long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Vec<libc::c_char>, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i64)  ; return __cpp2rust_new_node_8 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_class_std_basic_string_char___long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Vec<libc::c_char>, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let args =  args.as_ptr() as *mut (Vec<libc::c_char>, i64)  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_97_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_22 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(Vec<libc::c_char>, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_18 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(Vec<libc::c_char>, i64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(Vec<libc::c_char>, i64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_20 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_void_,
    allocator_: CxxAllocator<(i32, i64)>,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(i32, i64)> >>, ) { let hash =  hash.as_ptr() as *const std_hash_int_  ; let equal =  equal.as_ptr() as *const std_equal_to_void_  ; let allocator =  allocator.as_ptr() as *const CxxAllocator<(i32, i64)>  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(  * hash   ); (&raw mut (*this).equal_).write(  * equal   ); (&raw mut (*this).allocator_).write(Default::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
  { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(__object) , _count , ) }   ;
} pub unsafe fn constructor_13(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; (&raw mut (*this).head_).write( Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); __cpp2rust_copied_15 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_15(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . head_ =  Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link   ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, ( * ( * this ) . head_ ) . next ) ;
__v } ;
} pub unsafe fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn end_25 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
  { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , _count , ) }   ;
} pub unsafe fn find_61 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(&raw mut __v,  base_ptr!(  { let __object = this ; let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * key   , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__find_97_int ( LvalueRef::bind(__object) , LvalueRef ::bind ( _key ) , _code , ) }   , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; __cpp2rust_delete_13 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if   { let _a: *const CxxAllocator<(i32, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_17 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} else { { let mut position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::begin_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_13: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = & position ; temporary!(__tmp_13 = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::end_24 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_31 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) }   ) } { 'for_body: { { let mut __v: (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool)  = ZeroInitialization::zero_init();   { let __object = this ; let _node: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__new_83_struct_std_pair_const_int__long_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * ((std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut (i32, i64) ) ) ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__insert_node ( LvalueRef::bind(__object) , &raw mut __v , _node , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} } unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let mut count : usize = __cpp2rust_next_bucket_count_25 ( n , ) ;
;
;
if   ( n ) != ( 0_usize )   { ( * this ) . next_resize_ =   (   (   count as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if   ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ )   { ;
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
} ( { let __object = this ; let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__rehash ( LvalueRef::bind(__object) , _count , ) } ) ;
} else { ( * this ) . next_resize_ =   (   (   ( * this ) . bucket_count_ as f64   ) * (   ( * this ) . max_load_factor_ as f64   )   ) as usize   ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , mut code : usize , mut hint : *mut std___cpp2rust_hash_link , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
  { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this ) ,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   , _bucket , ) }   ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if ! ( (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_hash_iterator_std_pair_const_int__long___false_, bool) , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) ,   * ((std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32 )   , ) ;
;
;
{ { let mut found : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__find_97_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , code , ) ;
;
;
if ! ( found ).is_null() { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v,  base_ptr!(found , __base) as *mut std___cpp2rust_hash_link   ) ;
__v }  ,  false  ) ) ;
return ;
;
} } __return .write ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(this ) , node , code , std::ptr::null_mut() , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if (   ( count ) != ( ( * this ) . bucket_count_ )   ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__   , ) ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__new_83_struct_std_pair_const_int__long__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value ) , ) ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ;
( * last ) . next =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) ,  base_ptr!(node , __base) as *const std___cpp2rust_hash_link   , ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last =  base_ptr!(node , __base) as *mut std___cpp2rust_hash_link   ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __new_83_struct_std___cpp2rust_mapped_const_int_ref ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let args_0 =  args_0.as_ptr() as *mut std___cpp2rust_mapped  ; let args_1 =  args_1.as_ptr() as *const i32  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args_0 ) , LvalueRef ::bind ( args_1 ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_int__long__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(i32, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let args =  args.as_ptr() as *mut (i32, i64)  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_83_struct_std_pair_const_int__long_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(i32, i64) >, ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let args =  args.as_ptr() as *mut (i32, i64)  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __find_97_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this =  this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let key =  key.as_ptr() as *const i32  ; let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if (   * ( * this ) . buckets_ . offset ( ( bucket ) as isize )   ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (   ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket )   ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ =  derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__   ;
;
;
if (   ( ( * node ) . code ) == ( code )   ) && ( std_equal_to_void_ :: operator_call_1_const_int_ref_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__destroy ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . hash_ , ( * other ) . hash_ ) ;
_ = ( &raw const ( * this ) . equal_ , ( * other ) . equal_ ) ;
  { let _allocator: *mut CxxAllocator<(i32, i64)>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<(i32, i64)>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<(i32, i64)>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<(i32, i64)>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<(i32, i64)>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_21 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} else { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} } return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_26: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_27: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_ , }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i64 > { let this =  this.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut code : usize = StringHash::hash( &( * key )  ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_14: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_14 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__new_83_struct_std___cpp2rust_mapped_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_14 ) , LvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_5(this: *mut Self, mut __a0: usize , __a1: LvalueRef<Const<StringHash >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, __a3: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i64)> >>, ) { let __a1 =  __a1.as_ptr() as *const StringHash  ; let __a2 =  __a2.as_ptr() as *const std_equal_to_void_  ; let __a3 =  __a3.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i64)>  ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::constructor_1(&raw mut (*this).__base, __a0 , LvalueRef::bind(__a1 ), LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_ , }
impl std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { pub unsafe fn operator_index_3 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i64 > { let this =  this.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___  ; let key =  key.as_ptr() as *const i32  ; let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) ,   * key   , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__find_97_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { { temporary!(__tmp_15: std___cpp2rust_mapped = ZeroInitialization::zero_init());node =   { temporary!(__tmp_15 = <std___cpp2rust_mapped >::default() ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__new_83_struct_std___cpp2rust_mapped_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . __base ) , RvalueRef ::bind ( & mut __tmp_15 ) , LvalueRef ::bind ( key ) , ) }   } ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , std::ptr::null_mut() , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::constructor_13(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::constructor_15(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_5(this: *mut Self, mut __a0: usize , __a1: LvalueRef<Const<std_hash_int_ >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, __a3: LvalueRef<Const<CxxAllocator<(i32, i64)> >>, ) { let __a1 =  __a1.as_ptr() as *const std_hash_int_  ; let __a2 =  __a2.as_ptr() as *const std_equal_to_void_  ; let __a3 =  __a3.as_ptr() as *const CxxAllocator<(i32, i64)>  ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::constructor_1(&raw mut (*this).__base, __a0 , LvalueRef::bind(__a1 ), LvalueRef::bind(__a2 ), LvalueRef::bind(__a3 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__
{
    first_: RandomAccessIterator<Vec<libc::c_char>>,
    last_: RandomAccessIterator<Vec<libc::c_char>>,
    pred_: std_equal_to_void_,
}
impl std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
Constructor::construct( &raw mut (*this).last_ , ((last ).bind_lvalue_const(),)) ;
(&raw mut (*this).pred_).write(pred ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let this =  this.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__  ; 'loop_: while true { 'for_body: { object!(it,  RandomAccessIterator<Vec<libc::c_char>>  , |it| Constructor::construct( it , ((first ).bind_lvalue_const(),)) ); ;
;
object!(pattern,  RandomAccessIterator<Vec<libc::c_char>>  , |pattern| Constructor::construct( pattern , ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((& mut pattern ).bind_lvalue_const(), (& ( * this ) . last_ ).bind_lvalue_const()) { __return .write ( ( (  * first   ).clone() ,  (it ).clone() ) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((& mut it ).bind_lvalue_const(), (last ).bind_lvalue_const()) { __return .write ( ( (  * last   ).clone() ,  (  * last   ).clone() ) ) ;
return ;
;
} if ! (   { let _a: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; let _b: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& mut pattern ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ) { break ;
} PrefixIncrement::prefix_increment((& mut it ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut pattern ).bind_lvalue()).as_ptr() ;
} } PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__
{
    first_: RandomAccessIterator<i32>,
    last_: RandomAccessIterator<i32>,
    pred_: std_equal_to_void_,
}
impl std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
Constructor::construct( &raw mut (*this).last_ , ((last ).bind_lvalue_const(),)) ;
(&raw mut (*this).pred_).write(pred ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; let this =  this.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__  ; 'loop_: while true { 'for_body: { object!(it,  RandomAccessIterator<i32>  , |it| Constructor::construct( it , ((first ).bind_lvalue_const(),)) ); ;
;
object!(pattern,  RandomAccessIterator<i32>  , |pattern| Constructor::construct( pattern , ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((& mut pattern ).bind_lvalue_const(), (& ( * this ) . last_ ).bind_lvalue_const()) { __return .write ( ( (  * first   ).clone() ,  (it ).clone() ) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((& mut it ).bind_lvalue_const(), (last ).bind_lvalue_const()) { __return .write ( ( (  * last   ).clone() ,  (  * last   ).clone() ) ) ;
return ;
;
} if ! (   { let _a: *mut i32  = & mut ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; let _b: *mut i32  = & mut ( * ((Indirection::indirection((& mut pattern ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   ) { break ;
} PrefixIncrement::prefix_increment((& mut it ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut pattern ).bind_lvalue()).as_ptr() ;
} } PrefixIncrement::prefix_increment((first ).bind_lvalue()).as_ptr() ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { first_ : RandomAccessIterator<Vec<libc::c_char>> , size_ : isize , shifts_ : std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ , pred_ : std_equal_to_void_ , }
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut hash: StringHash , mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write({let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ); { temporary!(__tmp_16: CxxAllocator<(Vec<libc::c_char>, i64)> = ZeroInitialization::zero_init());std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_5(&raw mut (*this).shifts_, 0_usize , LvalueRef::bind(& hash ), LvalueRef::bind(& pred ), LvalueRef::bind(temporary!(__tmp_16 = CxxAllocator::zero_init() ) )) } ;
(&raw mut (*this).pred_).write(pred ); { let mut i : isize = 0_isize ;
;
;
'loop_: while   (   ( i ) + ( 1_isize )   ) < ( ( * this ) . size_ )   { 'for_body: { ( * ((  { let _key: *const Vec<libc::c_char>  = & ( * Subscripting::subscripting((& mut ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . shifts_ ) , LvalueRef ::bind ( _key ) , ) }   ).as_ptr() as *mut i64 ) ) =   ( (   ( ( * this ) . size_ ) - ( 1_isize )   ) - ( i ) ) as i64   ;
} i .prefix_inc() ;
} } } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; Constructor::construct( &raw mut (*this).first_ , ((& ( * _a0 ) . first_ ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_3(&raw mut (*this).shifts_, LvalueRef::bind(& ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; Constructor::construct( &raw mut (*this).first_ , ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_4(&raw mut (*this).shifts_, RvalueRef::bind(& mut ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let this =  this.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; if   ( ( * this ) . size_ ) == ( 0_isize )   { __return .write ( ( (  * first   ).clone() ,  (  * first   ).clone() ) ) ;
return ;
;
} 'loop_: while   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ) >= ( ( * this ) . size_ )   { let mut i : isize =   ( ( * this ) . size_ ) - ( 1_isize )   ;
;
;
'loop_: while   { let _a: *mut Vec<libc::c_char>  = & mut ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; let _b: *mut Vec<libc::c_char>  = & mut ( * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { if   ( i ) == ( 0_isize )   { __return .write ( ( (  * first   ).clone() ,  { let mut __v: RandomAccessIterator<Vec<libc::c_char>>  = ZeroInitialization::zero_init(); Addition::addition( &raw mut __v , (first ).bind_lvalue_const(), (&(( * this ) . size_ )).bind_lvalue_const()) ;
__v }  ) ) ;
return ;
;
} i .prefix_dec() ;
} let mut shift : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ =   { let _key: *const Vec<libc::c_char>  = & ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(  ( ( * this ) . size_ ) - ( 1_isize )   )).bind_lvalue_const()).as_ptr() ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::find_61 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , LvalueRef ::bind ( _key ) , ) }   ;
;
;
AdditionAssignment::addition_assignment((first ).bind_lvalue(), (&(  if { temporary!(__tmp_17: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = & shift ; temporary!(__tmp_17 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____true_::end_25 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , ) ); operator_eq_28 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_17 ) , ) }   } {   ( * this ) . size_ as i64   } else { (  * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ :: operator_arrow ( LvalueRef::bind(&raw const shift ) , )   ).1 } as isize   )).bind_lvalue_const()).as_ptr() ;
} __return .write ( ( (  * last   ).clone() ,  (  * last   ).clone() ) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { first_ : RandomAccessIterator<i32> , size_ : isize , shifts_ : std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ , pred_ : std_equal_to_void_ , }
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut hash: std_hash_int_ , mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write({let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ); { temporary!(__tmp_18: CxxAllocator<(i32, i64)> = ZeroInitialization::zero_init());std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_5(&raw mut (*this).shifts_, 0_usize , LvalueRef::bind(& hash ), LvalueRef::bind(& pred ), LvalueRef::bind(temporary!(__tmp_18 = CxxAllocator::zero_init() ) )) } ;
(&raw mut (*this).pred_).write(pred ); { let mut i : isize = 0_isize ;
;
;
'loop_: while   (   ( i ) + ( 1_isize )   ) < ( ( * this ) . size_ )   { 'for_body: { ( * ((  { let _key: *const i32  = & ( * Subscripting::subscripting((& mut ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ :: operator_index_3 ( LvalueRef::bind(&raw mut ( * this ) . shifts_ ) , LvalueRef ::bind ( _key ) , ) }   ).as_ptr() as *mut i64 ) ) =   ( (   ( ( * this ) . size_ ) - ( 1_isize )   ) - ( i ) ) as i64   ;
} i .prefix_inc() ;
} } } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; Constructor::construct( &raw mut (*this).first_ , ((& ( * _a0 ) . first_ ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_3(&raw mut (*this).shifts_, LvalueRef::bind(& ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; Constructor::construct( &raw mut (*this).first_ , ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_4(&raw mut (*this).shifts_, RvalueRef::bind(& mut ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; let this =  this.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; if   ( ( * this ) . size_ ) == ( 0_isize )   { __return .write ( ( (  * first   ).clone() ,  (  * first   ).clone() ) ) ;
return ;
;
} 'loop_: while   ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ) >= ( ( * this ) . size_ )   { let mut i : isize =   ( ( * this ) . size_ ) - ( 1_isize )   ;
;
;
'loop_: while   { let _a: *mut i32  = & mut ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; let _b: *mut i32  = & mut ( * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { if   ( i ) == ( 0_isize )   { __return .write ( ( (  * first   ).clone() ,  { let mut __v: RandomAccessIterator<i32>  = ZeroInitialization::zero_init(); Addition::addition( &raw mut __v , (first ).bind_lvalue_const(), (&(( * this ) . size_ )).bind_lvalue_const()) ;
__v }  ) ) ;
return ;
;
} i .prefix_dec() ;
} let mut shift : std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ =   { let _key: *const i32  = & ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(  ( ( * this ) . size_ ) - ( 1_isize )   )).bind_lvalue_const()).as_ptr() ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::find_61 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , LvalueRef ::bind ( _key ) , ) }   ;
;
;
AdditionAssignment::addition_assignment((first ).bind_lvalue(), (&(  if { temporary!(__tmp_19: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = & shift ; temporary!(__tmp_19 = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long____true_::end_25 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , ) ); operator_eq_29 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_19 ) , ) }   } {   ( * this ) . size_ as i64   } else { (  * std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ :: operator_arrow ( LvalueRef::bind(&raw const shift ) , )   ).1 } as isize   )).bind_lvalue_const()).as_ptr() ;
} __return .write ( ( (  * last   ).clone() ,  (  * last   ).clone() ) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut hash: StringHash , mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; { temporary!(__tmp_20: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_21: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(&raw mut (*this).searcher_, ParameterObject::bind(temporary!(__tmp_20, Constructor::construct( &raw mut __tmp_20 , ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_21, Constructor::construct( &raw mut __tmp_21 , ((last ).bind_lvalue_const(),)) )) , hash , pred ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_3(&raw mut (*this).searcher_, LvalueRef::bind(& ( * _a0 ) . searcher_ )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_4(&raw mut (*this).searcher_, RvalueRef::bind(& mut ( * _a0 ) . searcher_ )) ;
} pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; let this =  this.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ; { temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { temporary!(__tmp_22, Constructor::construct( &raw mut __tmp_22 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_23, Constructor::construct( &raw mut __tmp_23 , ((last ).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * this ) . searcher_ ) , __return , ParameterObject::bind(& mut __tmp_22) , ParameterObject::bind(& mut __tmp_23) , ) }   } ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut hash: std_hash_int_ , mut pred: std_equal_to_void_ , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; { temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(&raw mut (*this).searcher_, ParameterObject::bind(temporary!(__tmp_24, Constructor::construct( &raw mut __tmp_24 , ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_25, Constructor::construct( &raw mut __tmp_25 , ((last ).bind_lvalue_const(),)) )) , hash , pred ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_3(&raw mut (*this).searcher_, LvalueRef::bind(& ( * _a0 ) . searcher_ )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_4(&raw mut (*this).searcher_, RvalueRef::bind(& mut ( * _a0 ) . searcher_ )) ;
} pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<i32>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<i32>  ; let this =  this.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ; { temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());  { temporary!(__tmp_26, Constructor::construct( &raw mut __tmp_26 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_27, Constructor::construct( &raw mut __tmp_27 , ((last ).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * this ) . searcher_ ) , __return , ParameterObject::bind(& mut __tmp_26) , ParameterObject::bind(& mut __tmp_27) , ) }   } ;
return ;
;
} }
pub unsafe fn P_32(x: LvalueRef<Const<bool>>) {
    let x = x.as_ptr() as *const bool;
    {
        {
            (*libcc2rs::cout_unsafe()).put(*x);
        };
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
        }
    };
}
pub unsafe fn P_33(x: LvalueRef<Const<i64>>) {
    let x = x.as_ptr() as *const i64;
    {
        {
            (*libcc2rs::cout_unsafe()).put(*x);
        };
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
        }
    };
}
pub unsafe fn P_34(x: LvalueRef<Const<Vec<libc::c_char>>>) {
    let x = x.as_ptr() as *const Vec<libc::c_char>;
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*x)));
        };
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
        }
    };
}
pub unsafe fn P_35(x: LvalueRef<Const<i32>>) {
    let x = x.as_ptr() as *const i32;
    {
        {
            (*libcc2rs::cout_unsafe()).put(*x);
        };
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
        }
    };
}
pub unsafe fn show_36(c: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>) {
    let c = c.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    {
        (*libcc2rs::cout_unsafe()).put('[' as libc::c_char);
    };
    {
        let mut __begin0: RandomAccessIterator<Vec<libc::c_char>> = (*c).begin();
        let mut __end0: RandomAccessIterator<Vec<libc::c_char>> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const Vec<libc::c_char> =
                &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const())).as_ptr()
                    as *const Vec<libc::c_char>));
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*x)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_c_str((c"]\n".as_ptr()) as *const libc::c_char);
    };
}
pub unsafe fn show_37(c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = c.as_ptr() as *const CxxVector<i32>;
    {
        (*libcc2rs::cout_unsafe()).put('[' as libc::c_char);
    };
    {
        let mut __begin0: RandomAccessIterator<i32> = (*c).begin();
        let mut __end0: RandomAccessIterator<i32> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                .as_ptr() as *const i32));
            {
                {
                    (*libcc2rs::cout_unsafe()).put(*x);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_c_str((c"]\n".as_ptr()) as *const libc::c_char);
    };
}
pub unsafe fn run_38(
    values: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    last: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let values = values.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    let last = last.as_ptr() as *const Vec<libc::c_char>;
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_28: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_29: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_30: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_32: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_28 = (v).begin());
                    temporary!(__tmp_29 = (v).end());
                    temporary!(__tmp_30 = (o).begin());
                    temporary!(
                        __tmp_31,
                        Addition::addition(
                            &raw mut __tmp_31,
                            (temporary!(__tmp_32 = (o).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    );
                    partial_sort_copy_39(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_28),
                        ParameterObject::bind(&mut __tmp_29),
                        ParameterObject::bind(&mut __tmp_30),
                        ParameterObject::bind(&mut __tmp_31),
                    )
                };
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_34: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_33: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_33 = {
                        temporary!(__tmp_34 = (v).begin());
                        temporary!(__tmp_35 = (v).end());
                        is_heap_40(
                            ParameterObject::bind(&mut __tmp_34),
                            ParameterObject::bind(&mut __tmp_35),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_33))
            }
        };
        {
            temporary!(__tmp_39: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_40: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_36 = (match (
                        temporary!(__tmp_38, {
                            temporary!(__tmp_39 = (v).begin());
                            temporary!(__tmp_40 = (v).end());
                            is_heap_until_41(
                                &raw mut __tmp_38,
                                ParameterObject::bind(&mut __tmp_39),
                                ParameterObject::bind(&mut __tmp_40),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_42 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_37, __tmp_41) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_37).bind_lvalue_const(),
                                    (__tmp_41).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_36))
            }
        };
        {
            temporary!(__tmp_44: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_43: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_43 = {
                        temporary!(__tmp_44 = (v).begin());
                        temporary!(__tmp_45 = (v).end());
                        is_sorted_42(
                            ParameterObject::bind(&mut __tmp_44),
                            ParameterObject::bind(&mut __tmp_45),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_43))
            }
        };
        {
            temporary!(__tmp_49: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_50: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_48: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_46 = (match (
                        temporary!(__tmp_48, {
                            temporary!(__tmp_49 = (v).begin());
                            temporary!(__tmp_50 = (v).end());
                            is_sorted_until_43(
                                &raw mut __tmp_48,
                                ParameterObject::bind(&mut __tmp_49),
                                ParameterObject::bind(&mut __tmp_50),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_52 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_47, __tmp_51) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_47).bind_lvalue_const(),
                                    (__tmp_51).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_46))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_55: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_56: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_54: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_53: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_57: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_53,
                    Constructor::construct(
                        &raw mut __tmp_53,
                        ((temporary!(__tmp_54, {
                            let __it = (temporary!(__tmp_55 = (v).begin()))
                                .bind_parameter_object()
                                .as_ptr();
                            let __last = (temporary!(__tmp_56 = (v).end()))
                                .bind_parameter_object()
                                .as_ptr();
                            if Cpp17EqualityComparable::is_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                Constructor::construct(&raw mut __tmp_54, (__last.bind_rvalue(),));
                            } else {
                                Constructor::construct(
                                    &raw mut __tmp_54,
                                    (__it.bind_lvalue_const(),),
                                );
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            (&raw mut __tmp_54).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __tmp_54).bind_lvalue(),
                                        );
                                        MoveAssignable::move_assign(
                                            Indirection::indirection(
                                                (&raw mut __tmp_54).bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(__it.bind_lvalue_const())
                                                .as_ptr()
                                                .bind_rvalue(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                PrefixIncrement::prefix_increment(
                                    (&raw mut __tmp_54).bind_lvalue(),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_57,
                    Constructor::construct(
                        &raw mut __tmp_57,
                        ((&mut ((v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_58: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_58 = (v).begin());
                temporary!(__tmp_59 = (v).end());
                unique_copy_44(
                    ParameterObject::bind(&mut __tmp_58),
                    ParameterObject::bind(&mut __tmp_59),
                    back_inserter_0(LvalueRef::bind(&mut o)),
                )
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_63: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_62: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_66: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_60: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_60 = (match (
                        temporary!(__tmp_62, {
                            temporary!(__tmp_63 = (v).begin());
                            temporary!(__tmp_64 = (v).end());
                            adjacent_find_45(
                                &raw mut __tmp_62,
                                ParameterObject::bind(&mut __tmp_63),
                                ParameterObject::bind(&mut __tmp_64),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_66 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_61, __tmp_65) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_61).bind_lvalue_const(),
                                    (__tmp_65).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_60))
            }
        };
        {
            temporary!(__tmp_70: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_71: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_69: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_73: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_67 = (match (
                        temporary!(__tmp_69, {
                            temporary!(__tmp_70 = (v).begin());
                            temporary!(__tmp_71 = (v).end());
                            adjacent_find_46(
                                &raw mut __tmp_69,
                                ParameterObject::bind(&mut __tmp_70),
                                ParameterObject::bind(&mut __tmp_71),
                                <std_less_void_>::default(),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_73 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_68, __tmp_72) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_68).bind_lvalue_const(),
                                    (__tmp_72).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_67))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_77: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_78: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_80: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_79: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_81: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_84: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_74: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_74 = (match (
                        temporary!(__tmp_76, {
                            temporary!(__tmp_77 = (v).begin());
                            temporary!(__tmp_78 = (v).end());
                            temporary!(
                                __tmp_79,
                                Addition::addition(
                                    &raw mut __tmp_79,
                                    (temporary!(__tmp_80 = (v).begin())).bind_lvalue_const(),
                                    (&(1_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_81,
                                Addition::addition(
                                    &raw mut __tmp_81,
                                    (temporary!(__tmp_82 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            search_47(
                                &raw mut __tmp_76,
                                ParameterObject::bind(&mut __tmp_77),
                                ParameterObject::bind(&mut __tmp_78),
                                ParameterObject::bind(&mut __tmp_79),
                                ParameterObject::bind(&mut __tmp_81),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_84 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_75, __tmp_83) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_75).bind_lvalue_const(),
                                    (__tmp_83).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_74))
            }
        };
        {
            temporary!(__tmp_88: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_89: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_90: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_93: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_92: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_87: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_95: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_85 = (match (
                        temporary!(__tmp_87, {
                            temporary!(__tmp_88 = (v).begin());
                            temporary!(__tmp_89 = (v).end());
                            temporary!(
                                __tmp_90,
                                Addition::addition(
                                    &raw mut __tmp_90,
                                    (temporary!(__tmp_91 = (v).begin())).bind_lvalue_const(),
                                    (&(1_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_92,
                                Addition::addition(
                                    &raw mut __tmp_92,
                                    (temporary!(__tmp_93 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            find_end_48(
                                &raw mut __tmp_87,
                                ParameterObject::bind(&mut __tmp_88),
                                ParameterObject::bind(&mut __tmp_89),
                                ParameterObject::bind(&mut __tmp_90),
                                ParameterObject::bind(&mut __tmp_92),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_95 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_86, __tmp_94) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_86).bind_lvalue_const(),
                                    (__tmp_94).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_85))
            }
        };
        {
            temporary!(__tmp_99: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_100: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_98: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_102: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_96: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_96 = (match (
                        temporary!(__tmp_98, {
                            temporary!(__tmp_99 = (v).begin());
                            temporary!(__tmp_100 = (v).end());
                            let _value: *const Vec<libc::c_char> = &(*(v).element(1_usize));
                            search_n_49(
                                &raw mut __tmp_98,
                                ParameterObject::bind(&mut __tmp_99),
                                ParameterObject::bind(&mut __tmp_100),
                                2,
                                LvalueRef::bind(_value),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_102 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_97, __tmp_101) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_97).bind_lvalue_const(),
                                    (__tmp_101).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_96))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_106: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_107: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_110: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_109: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_112: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_111: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_108: std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_105: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_114: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_103: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_103 = (match (
                        temporary!(__tmp_105, {
                            temporary!(__tmp_106 = (v).begin());
                            temporary!(__tmp_107 = (v).end());
                            temporary!(__tmp_108, std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(&raw mut __tmp_108, ParameterObject::bind(temporary!(__tmp_109, Addition::addition( &raw mut __tmp_109 , (temporary!(__tmp_110 = (v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_111, Addition::addition( &raw mut __tmp_111 , (temporary!(__tmp_112 = (v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , StringHash , <std_equal_to_void_ >::default() ) );
                            search_50(
                                &raw mut __tmp_105,
                                ParameterObject::bind(&mut __tmp_106),
                                ParameterObject::bind(&mut __tmp_107),
                                LvalueRef::bind(&mut __tmp_108),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_114 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_104, __tmp_113) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_104).bind_lvalue_const(),
                                    (__tmp_113).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_103))
            }
        };
        {
            temporary!(__tmp_118: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_119: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_122: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_121: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_124: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_123: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_120: std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_117: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_126: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_115: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_115 = (match (
                        temporary!(__tmp_117, {
                            temporary!(__tmp_118 = (v).begin());
                            temporary!(__tmp_119 = (v).end());
                            temporary!(__tmp_120, std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__::constructor_1(&raw mut __tmp_120, ParameterObject::bind(temporary!(__tmp_121, Addition::addition( &raw mut __tmp_121 , (temporary!(__tmp_122 = (v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_123, Addition::addition( &raw mut __tmp_123 , (temporary!(__tmp_124 = (v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_equal_to_void_ >::default() ) );
                            search_51(
                                &raw mut __tmp_117,
                                ParameterObject::bind(&mut __tmp_118),
                                ParameterObject::bind(&mut __tmp_119),
                                LvalueRef::bind(&mut __tmp_120),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_126 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_116, __tmp_125) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_116).bind_lvalue_const(),
                                    (__tmp_125).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_115))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_130: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_131: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_133: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_132: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_135: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_134: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_129: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_137: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_127: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_127 = (match (
                        temporary!(__tmp_129, {
                            temporary!(__tmp_130 = (v).begin());
                            temporary!(__tmp_131 = (v).end());
                            temporary!(
                                __tmp_132,
                                Addition::addition(
                                    &raw mut __tmp_132,
                                    (temporary!(__tmp_133 = (v).begin())).bind_lvalue_const(),
                                    (&(2_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_134,
                                Addition::addition(
                                    &raw mut __tmp_134,
                                    (temporary!(__tmp_135 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            find_first_of_52(
                                &raw mut __tmp_129,
                                ParameterObject::bind(&mut __tmp_130),
                                ParameterObject::bind(&mut __tmp_131),
                                ParameterObject::bind(&mut __tmp_132),
                                ParameterObject::bind(&mut __tmp_134),
                            )
                        })
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                        temporary!(__tmp_137 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>,
                    ) {
                        (__tmp_128, __tmp_136) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_128).bind_lvalue_const(),
                                    (__tmp_136).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_127))
            }
        };
        {
            temporary!(__tmp_139: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_140: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_138: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_138 = {
                        temporary!(__tmp_139 = (v).begin());
                        temporary!(__tmp_140 = (v).end());
                        let _first2: std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = vector_rbegin_53 ( LvalueRef ::bind ( & mut v ) , ) ;
                        is_permutation_54(
                            ParameterObject::bind(&mut __tmp_139),
                            ParameterObject::bind(&mut __tmp_140),
                            _first2,
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_138))
            }
        };
        {
            temporary!(__tmp_142: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_143: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_144: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_145: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_141: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_141 = {
                        temporary!(__tmp_142 = (v).begin());
                        temporary!(__tmp_143 = (v).end());
                        temporary!(__tmp_144 = (o).begin());
                        temporary!(__tmp_145 = (o).end());
                        is_permutation_55(
                            ParameterObject::bind(&mut __tmp_142),
                            ParameterObject::bind(&mut __tmp_143),
                            ParameterObject::bind(&mut __tmp_144),
                            ParameterObject::bind(&mut __tmp_145),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_141))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_147: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_148: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_146: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            P_34(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_146, {
                        let __it = (temporary!(__tmp_147 = (v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_148 = (v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_146, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_146).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_146).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)),
            ))
        };
        {
            temporary!(__tmp_150: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_151: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_149: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            P_34(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_149, {
                        temporary!(__tmp_150 = (v).begin());
                        temporary!(__tmp_151 = (v).end());
                        min_element_56(
                            &raw mut __tmp_149,
                            ParameterObject::bind(&mut __tmp_150),
                            ParameterObject::bind(&mut __tmp_151),
                        )
                    }))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)),
            ))
        };
        object!(
            p,
            (
                RandomAccessIterator<Vec<libc::c_char>>,
                RandomAccessIterator<Vec<libc::c_char>>
            ),
            |p| {
                temporary!(__tmp_152: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_153: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_152 = (v).begin());
                    temporary!(__tmp_153 = (v).end());
                    minmax_element_57(
                        p,
                        ParameterObject::bind(&mut __tmp_152),
                        ParameterObject::bind(&mut __tmp_153),
                    )
                }
            }
        );
        P_34(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).0).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)),
        ));
        P_34(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).1).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)),
        ));
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        {
            temporary!(__tmp_155: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_156: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_157: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_158: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_154: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_154 = {
                        temporary!(__tmp_155 = (v).begin());
                        temporary!(__tmp_156 = (v).end());
                        temporary!(__tmp_157 = (o).begin());
                        temporary!(__tmp_158 = (o).end());
                        lexicographical_compare_58(
                            ParameterObject::bind(&mut __tmp_155),
                            ParameterObject::bind(&mut __tmp_156),
                            ParameterObject::bind(&mut __tmp_157),
                            ParameterObject::bind(&mut __tmp_158),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_154))
            }
        };
        {
            temporary!(__tmp_160: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_161: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_162: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_163: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_159: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_159 = libcc2rs::is_lt({
                        temporary!(__tmp_160 = (v).begin());
                        temporary!(__tmp_161 = (v).end());
                        temporary!(__tmp_162 = (o).begin());
                        temporary!(__tmp_163 = (o).end());
                        lexicographical_compare_three_way_59(
                            ParameterObject::bind(&mut __tmp_160),
                            ParameterObject::bind(&mut __tmp_161),
                            ParameterObject::bind(&mut __tmp_162),
                            ParameterObject::bind(&mut __tmp_163),
                        )
                    })
                );
                P_32(LvalueRef::bind(&mut __tmp_159))
            }
        };
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<Vec<libc::c_char>>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<Vec<libc::c_char>>, |w| Constructor::construct(
            w,
            ()
        ));
        P_34(LvalueRef::bind({
            let __a: *const _ = &mut *(v).element(0_usize);
            let __b: *const _ = &mut *(v).element(1_usize);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }));
        {
            temporary!(__tmp_166: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_165: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_164, {
                    temporary!(
                        __tmp_165 = CxxInitializerList::new(
                            temporary!(
                                __tmp_166 = [
                                    (*(v).element(0_usize)).clone(),
                                    (*(v).element(1_usize)).clone(),
                                    (*(v).element(2_usize)).clone(),
                                ]
                            ) as *const Vec<libc::c_char>,
                            3
                        )
                    );
                    min_60(&raw mut __tmp_164, ParameterObject::bind(&mut __tmp_165))
                });
                P_34(LvalueRef::bind(&mut __tmp_164))
            }
        };
        P_34(LvalueRef::bind(
            ({
                let _value: *const Vec<libc::c_char> = &(*(v).element(0_usize));
                let _low: *const Vec<libc::c_char> = &(*(v).element(1_usize));
                let _high: *const Vec<libc::c_char> = if libcc2rs::is_lt(StrongOrdering::from(
                    (*(v).element(2_usize)).compare_chars((*(v).element(1_usize)).chars()),
                )) {
                    &mut (*(v).element(1_usize)) as *mut Vec<libc::c_char>
                } else {
                    &mut (*(v).element(2_usize)) as *mut Vec<libc::c_char>
                };
                clamp_61(
                    LvalueRef::bind(_value),
                    LvalueRef::bind(_low),
                    LvalueRef::bind(_high),
                )
            })
            .as_ptr() as *const Vec<libc::c_char>,
        ));
        object!(
            m,
            (
                LvalueRef<Const<Vec<libc::c_char>>>,
                LvalueRef<Const<Vec<libc::c_char>>>
            ),
            |m| ({
                let _a: *const Vec<libc::c_char> = &(*(v).element(0_usize));
                let _b: *const Vec<libc::c_char> = &(*(v).element(1_usize));
                minmax_62(m, LvalueRef::bind(_a), LvalueRef::bind(_b))
            })
        );
        P_34(LvalueRef::bind((m).0.as_ptr() as *const Vec<libc::c_char>));
        object!(l, (Vec<libc::c_char>, Vec<libc::c_char>), |l| {
            temporary!(__tmp_168: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_167: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_167 = CxxInitializerList::new(
                        temporary!(
                            __tmp_168 = [
                                (*(v).element(0_usize)).clone(),
                                (*(v).element(1_usize)).clone(),
                                (*(v).element(2_usize)).clone(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        3
                    )
                );
                minmax_63(l, ParameterObject::bind(&mut __tmp_167))
            }
        });
        P_34(LvalueRef::bind(&(l).1));
        show_36(LvalueRef::bind(&v));
        show_36(LvalueRef::bind(&o));
        show_36(LvalueRef::bind(&w));
    }
}
pub unsafe fn run_64(values: LvalueRef<Const<CxxVector<i32>>>, last: LvalueRef<Const<i32>>) {
    let values = values.as_ptr() as *const CxxVector<i32>;
    let last = last.as_ptr() as *const i32;
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_169: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_170: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_171: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_173: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_172: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                {
                    temporary!(__tmp_169 = (v).begin());
                    temporary!(__tmp_170 = (v).end());
                    temporary!(__tmp_171 = (o).begin());
                    temporary!(
                        __tmp_172,
                        Addition::addition(
                            &raw mut __tmp_172,
                            (temporary!(__tmp_173 = (o).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    );
                    partial_sort_copy_65(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_169),
                        ParameterObject::bind(&mut __tmp_170),
                        ParameterObject::bind(&mut __tmp_171),
                        ParameterObject::bind(&mut __tmp_172),
                    )
                };
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_175: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_176: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_174: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_174 = {
                        temporary!(__tmp_175 = (v).begin());
                        temporary!(__tmp_176 = (v).end());
                        is_heap_66(
                            ParameterObject::bind(&mut __tmp_175),
                            ParameterObject::bind(&mut __tmp_176),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_174))
            }
        };
        {
            temporary!(__tmp_180: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_181: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_179: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_183: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_177: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_177 = (match (
                        temporary!(__tmp_179, {
                            temporary!(__tmp_180 = (v).begin());
                            temporary!(__tmp_181 = (v).end());
                            is_heap_until_67(
                                &raw mut __tmp_179,
                                ParameterObject::bind(&mut __tmp_180),
                                ParameterObject::bind(&mut __tmp_181),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_183 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_178, __tmp_182) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_178).bind_lvalue_const(),
                                    (__tmp_182).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_177))
            }
        };
        {
            temporary!(__tmp_185: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_186: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_184: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_184 = {
                        temporary!(__tmp_185 = (v).begin());
                        temporary!(__tmp_186 = (v).end());
                        is_sorted_68(
                            ParameterObject::bind(&mut __tmp_185),
                            ParameterObject::bind(&mut __tmp_186),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_184))
            }
        };
        {
            temporary!(__tmp_190: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_191: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_189: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_193: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_187: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_187 = (match (
                        temporary!(__tmp_189, {
                            temporary!(__tmp_190 = (v).begin());
                            temporary!(__tmp_191 = (v).end());
                            is_sorted_until_69(
                                &raw mut __tmp_189,
                                ParameterObject::bind(&mut __tmp_190),
                                ParameterObject::bind(&mut __tmp_191),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_193 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_188, __tmp_192) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_188).bind_lvalue_const(),
                                    (__tmp_192).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_187))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_196: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_197: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_195: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_194: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_198: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_194,
                    Constructor::construct(
                        &raw mut __tmp_194,
                        ((temporary!(__tmp_195, {
                            let __it = (temporary!(__tmp_196 = (v).begin()))
                                .bind_parameter_object()
                                .as_ptr();
                            let __last = (temporary!(__tmp_197 = (v).end()))
                                .bind_parameter_object()
                                .as_ptr();
                            if Cpp17EqualityComparable::is_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                Constructor::construct(&raw mut __tmp_195, (__last.bind_rvalue(),));
                            } else {
                                Constructor::construct(
                                    &raw mut __tmp_195,
                                    (__it.bind_lvalue_const(),),
                                );
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            (&raw mut __tmp_195).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __tmp_195).bind_lvalue(),
                                        );
                                        MoveAssignable::move_assign(
                                            Indirection::indirection(
                                                (&raw mut __tmp_195).bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(__it.bind_lvalue_const())
                                                .as_ptr()
                                                .bind_rvalue(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                PrefixIncrement::prefix_increment(
                                    (&raw mut __tmp_195).bind_lvalue(),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_198,
                    Constructor::construct(
                        &raw mut __tmp_198,
                        ((&mut ((v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_199: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_200: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_199 = (v).begin());
                temporary!(__tmp_200 = (v).end());
                unique_copy_70(
                    ParameterObject::bind(&mut __tmp_199),
                    ParameterObject::bind(&mut __tmp_200),
                    back_inserter_1(LvalueRef::bind(&mut o)),
                )
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_204: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_205: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_203: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_207: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_201: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_201 = (match (
                        temporary!(__tmp_203, {
                            temporary!(__tmp_204 = (v).begin());
                            temporary!(__tmp_205 = (v).end());
                            adjacent_find_71(
                                &raw mut __tmp_203,
                                ParameterObject::bind(&mut __tmp_204),
                                ParameterObject::bind(&mut __tmp_205),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_207 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_202, __tmp_206) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_202).bind_lvalue_const(),
                                    (__tmp_206).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_201))
            }
        };
        {
            temporary!(__tmp_211: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_212: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_210: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_214: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_208: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_208 = (match (
                        temporary!(__tmp_210, {
                            temporary!(__tmp_211 = (v).begin());
                            temporary!(__tmp_212 = (v).end());
                            adjacent_find_72(
                                &raw mut __tmp_210,
                                ParameterObject::bind(&mut __tmp_211),
                                ParameterObject::bind(&mut __tmp_212),
                                <std_less_void_>::default(),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_214 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_209, __tmp_213) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_209).bind_lvalue_const(),
                                    (__tmp_213).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_208))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_218: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_219: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_221: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_220: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_223: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_222: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_217: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_225: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_215: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_215 = (match (
                        temporary!(__tmp_217, {
                            temporary!(__tmp_218 = (v).begin());
                            temporary!(__tmp_219 = (v).end());
                            temporary!(
                                __tmp_220,
                                Addition::addition(
                                    &raw mut __tmp_220,
                                    (temporary!(__tmp_221 = (v).begin())).bind_lvalue_const(),
                                    (&(1_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_222,
                                Addition::addition(
                                    &raw mut __tmp_222,
                                    (temporary!(__tmp_223 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            search_73(
                                &raw mut __tmp_217,
                                ParameterObject::bind(&mut __tmp_218),
                                ParameterObject::bind(&mut __tmp_219),
                                ParameterObject::bind(&mut __tmp_220),
                                ParameterObject::bind(&mut __tmp_222),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_225 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_216, __tmp_224) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_216).bind_lvalue_const(),
                                    (__tmp_224).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_215))
            }
        };
        {
            temporary!(__tmp_229: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_230: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_232: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_231: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_234: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_233: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_228: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_236: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_226: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_226 = (match (
                        temporary!(__tmp_228, {
                            temporary!(__tmp_229 = (v).begin());
                            temporary!(__tmp_230 = (v).end());
                            temporary!(
                                __tmp_231,
                                Addition::addition(
                                    &raw mut __tmp_231,
                                    (temporary!(__tmp_232 = (v).begin())).bind_lvalue_const(),
                                    (&(1_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_233,
                                Addition::addition(
                                    &raw mut __tmp_233,
                                    (temporary!(__tmp_234 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            find_end_74(
                                &raw mut __tmp_228,
                                ParameterObject::bind(&mut __tmp_229),
                                ParameterObject::bind(&mut __tmp_230),
                                ParameterObject::bind(&mut __tmp_231),
                                ParameterObject::bind(&mut __tmp_233),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_236 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_227, __tmp_235) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_227).bind_lvalue_const(),
                                    (__tmp_235).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_226))
            }
        };
        {
            temporary!(__tmp_240: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_241: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_239: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_243: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_237: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_237 = (match (
                        temporary!(__tmp_239, {
                            temporary!(__tmp_240 = (v).begin());
                            temporary!(__tmp_241 = (v).end());
                            let _value: *const i32 = &(*(v).element(1_usize));
                            search_n_75(
                                &raw mut __tmp_239,
                                ParameterObject::bind(&mut __tmp_240),
                                ParameterObject::bind(&mut __tmp_241),
                                2,
                                LvalueRef::bind(_value),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_243 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_238, __tmp_242) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_238).bind_lvalue_const(),
                                    (__tmp_242).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_237))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_247: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_248: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_251: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_250: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_253: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_252: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_249: std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_246: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_255: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_244: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_244 = (match (
                        temporary!(__tmp_246, {
                            temporary!(__tmp_247 = (v).begin());
                            temporary!(__tmp_248 = (v).end());
                            temporary!(__tmp_249, std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(&raw mut __tmp_249, ParameterObject::bind(temporary!(__tmp_250, Addition::addition( &raw mut __tmp_250 , (temporary!(__tmp_251 = (v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_252, Addition::addition( &raw mut __tmp_252 , (temporary!(__tmp_253 = (v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_hash_int_ >::default() , <std_equal_to_void_ >::default() ) );
                            search_76(
                                &raw mut __tmp_246,
                                ParameterObject::bind(&mut __tmp_247),
                                ParameterObject::bind(&mut __tmp_248),
                                LvalueRef::bind(&mut __tmp_249),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_255 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_245, __tmp_254) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_245).bind_lvalue_const(),
                                    (__tmp_254).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_244))
            }
        };
        {
            temporary!(__tmp_259: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_260: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_263: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_262: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_265: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_264: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_261: std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_258: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_267: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_256: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_256 = (match (
                        temporary!(__tmp_258, {
                            temporary!(__tmp_259 = (v).begin());
                            temporary!(__tmp_260 = (v).end());
                            temporary!(__tmp_261, std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__::constructor_1(&raw mut __tmp_261, ParameterObject::bind(temporary!(__tmp_262, Addition::addition( &raw mut __tmp_262 , (temporary!(__tmp_263 = (v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_264, Addition::addition( &raw mut __tmp_264 , (temporary!(__tmp_265 = (v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_equal_to_void_ >::default() ) );
                            search_77(
                                &raw mut __tmp_258,
                                ParameterObject::bind(&mut __tmp_259),
                                ParameterObject::bind(&mut __tmp_260),
                                LvalueRef::bind(&mut __tmp_261),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_267 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_257, __tmp_266) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_257).bind_lvalue_const(),
                                    (__tmp_266).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_256))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_271: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_272: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_274: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_273: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_276: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_275: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_270: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_278: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_268: i64 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_268 = (match (
                        temporary!(__tmp_270, {
                            temporary!(__tmp_271 = (v).begin());
                            temporary!(__tmp_272 = (v).end());
                            temporary!(
                                __tmp_273,
                                Addition::addition(
                                    &raw mut __tmp_273,
                                    (temporary!(__tmp_274 = (v).begin())).bind_lvalue_const(),
                                    (&(2_isize)).bind_lvalue_const()
                                )
                            );
                            temporary!(
                                __tmp_275,
                                Addition::addition(
                                    &raw mut __tmp_275,
                                    (temporary!(__tmp_276 = (v).begin())).bind_lvalue_const(),
                                    (&(3_isize)).bind_lvalue_const()
                                )
                            );
                            find_first_of_78(
                                &raw mut __tmp_270,
                                ParameterObject::bind(&mut __tmp_271),
                                ParameterObject::bind(&mut __tmp_272),
                                ParameterObject::bind(&mut __tmp_273),
                                ParameterObject::bind(&mut __tmp_275),
                            )
                        }) as *const RandomAccessIterator<i32>,
                        temporary!(__tmp_278 = (v).begin()) as *const RandomAccessIterator<i32>,
                    ) {
                        (__tmp_269, __tmp_277) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_269).bind_lvalue_const(),
                                    (__tmp_277).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64
                );
                P_33(LvalueRef::bind(&mut __tmp_268))
            }
        };
        {
            temporary!(__tmp_280: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_281: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_279: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_279 = {
                        temporary!(__tmp_280 = (v).begin());
                        temporary!(__tmp_281 = (v).end());
                        let _first2: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = vector_rbegin_79 ( LvalueRef ::bind ( & mut v ) , ) ;
                        is_permutation_80(
                            ParameterObject::bind(&mut __tmp_280),
                            ParameterObject::bind(&mut __tmp_281),
                            _first2,
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_279))
            }
        };
        {
            temporary!(__tmp_283: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_284: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_285: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_286: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_282: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_282 = {
                        temporary!(__tmp_283 = (v).begin());
                        temporary!(__tmp_284 = (v).end());
                        temporary!(__tmp_285 = (o).begin());
                        temporary!(__tmp_286 = (o).end());
                        is_permutation_81(
                            ParameterObject::bind(&mut __tmp_283),
                            ParameterObject::bind(&mut __tmp_284),
                            ParameterObject::bind(&mut __tmp_285),
                            ParameterObject::bind(&mut __tmp_286),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_282))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_288: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_289: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_287: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            P_35(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_287, {
                        let __it = (temporary!(__tmp_288 = (v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_289 = (v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct(&raw mut __tmp_287, (__it.bind_lvalue_const(),));
                        if NotEqualComparable::is_not_equal(
                            __it.bind_lvalue_const(),
                            __last.bind_lvalue_const(),
                        ) {
                            PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                if LessThanComparable::is_less(
                                    Indirection::indirection(
                                        (&raw mut __tmp_287).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_287).bind_lvalue(),
                                        __it.bind_lvalue_const(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                            }
                        }
                    }))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut i32)),
            ))
        };
        {
            temporary!(__tmp_291: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_292: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_290: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            P_35(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_290, {
                        temporary!(__tmp_291 = (v).begin());
                        temporary!(__tmp_292 = (v).end());
                        min_element_82(
                            &raw mut __tmp_290,
                            ParameterObject::bind(&mut __tmp_291),
                            ParameterObject::bind(&mut __tmp_292),
                        )
                    }))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut i32)),
            ))
        };
        object!(
            p,
            (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
            |p| {
                temporary!(__tmp_293: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_294: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_293 = (v).begin());
                    temporary!(__tmp_294 = (v).end());
                    minmax_element_83(
                        p,
                        ParameterObject::bind(&mut __tmp_293),
                        ParameterObject::bind(&mut __tmp_294),
                    )
                }
            }
        );
        P_35(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).0).bind_lvalue_const())).as_ptr() as *mut i32)),
        ));
        P_35(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).1).bind_lvalue_const())).as_ptr() as *mut i32)),
        ));
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        {
            temporary!(__tmp_296: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_297: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_298: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_299: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_295: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_295 = {
                        temporary!(__tmp_296 = (v).begin());
                        temporary!(__tmp_297 = (v).end());
                        temporary!(__tmp_298 = (o).begin());
                        temporary!(__tmp_299 = (o).end());
                        lexicographical_compare_84(
                            ParameterObject::bind(&mut __tmp_296),
                            ParameterObject::bind(&mut __tmp_297),
                            ParameterObject::bind(&mut __tmp_298),
                            ParameterObject::bind(&mut __tmp_299),
                        )
                    }
                );
                P_32(LvalueRef::bind(&mut __tmp_295))
            }
        };
        {
            temporary!(__tmp_301: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_302: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_303: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_304: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_300: bool = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_300 = libcc2rs::is_lt({
                        temporary!(__tmp_301 = (v).begin());
                        temporary!(__tmp_302 = (v).end());
                        temporary!(__tmp_303 = (o).begin());
                        temporary!(__tmp_304 = (o).end());
                        lexicographical_compare_three_way_85(
                            ParameterObject::bind(&mut __tmp_301),
                            ParameterObject::bind(&mut __tmp_302),
                            ParameterObject::bind(&mut __tmp_303),
                            ParameterObject::bind(&mut __tmp_304),
                        )
                    })
                );
                P_32(LvalueRef::bind(&mut __tmp_300))
            }
        };
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
    {
        object!(v, CxxVector<i32>, |v| Constructor::construct(
            v,
            ((values).bind_lvalue_const(),)
        ));
        object!(o, CxxVector<i32>, |o| Constructor::construct(
            o,
            ((v).size(),)
        ));
        object!(w, CxxVector<i32>, |w| Constructor::construct(w, ()));
        P_35(LvalueRef::bind({
            let __a: *const _ = &mut *(v).element(0_usize);
            let __b: *const _ = &mut *(v).element(1_usize);
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }));
        {
            temporary!(__tmp_307: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_306: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_305: i32 = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_305 = {
                        temporary!(
                            __tmp_306 = CxxInitializerList::new(
                                temporary!(
                                    __tmp_307 = [
                                        *(v).element(0_usize),
                                        *(v).element(1_usize),
                                        *(v).element(2_usize),
                                    ]
                                ) as *const i32,
                                3
                            )
                        );
                        min_86(ParameterObject::bind(&mut __tmp_306))
                    }
                );
                P_35(LvalueRef::bind(&mut __tmp_305))
            }
        };
        P_35(LvalueRef::bind(
            ({
                let _value: *const i32 = &(*(v).element(0_usize));
                let _low: *const i32 = &(*(v).element(1_usize));
                let _high: *const i32 = if (*(v).element(2_usize)) < (*(v).element(1_usize)) {
                    &mut (*(v).element(1_usize)) as *mut i32
                } else {
                    &mut (*(v).element(2_usize)) as *mut i32
                };
                clamp_87(
                    LvalueRef::bind(_value),
                    LvalueRef::bind(_low),
                    LvalueRef::bind(_high),
                )
            })
            .as_ptr() as *const i32,
        ));
        object!(m, (LvalueRef<Const<i32>>, LvalueRef<Const<i32>>), |m| ({
            let _a: *const i32 = &(*(v).element(0_usize));
            let _b: *const i32 = &(*(v).element(1_usize));
            minmax_88(m, LvalueRef::bind(_a), LvalueRef::bind(_b))
        }));
        P_35(LvalueRef::bind((m).0.as_ptr() as *const i32));
        object!(l, (i32, i32), |l| {
            temporary!(__tmp_309: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_308: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_308 = CxxInitializerList::new(
                        temporary!(
                            __tmp_309 = [
                                *(v).element(0_usize),
                                *(v).element(1_usize),
                                *(v).element(2_usize),
                            ]
                        ) as *const i32,
                        3
                    )
                );
                minmax_89(l, ParameterObject::bind(&mut __tmp_308))
            }
        });
        P_35(LvalueRef::bind(&(l).1));
        show_37(LvalueRef::bind(&v));
        show_37(LvalueRef::bind(&o));
        show_37(LvalueRef::bind(&w));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_311: [ Vec<libc::c_char> ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_310: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_312: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_310,
                Constructor::construct(
                    &raw mut __tmp_310,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_311 = [
                                std::slice::from_raw_parts(
                                    c"d".as_ptr(),
                                    (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"b".as_ptr(),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"b".as_ptr(),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"a".as_ptr(),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"e".as_ptr(),
                                    (0..).take_while(|&i| *(c"e".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"c".as_ptr(),
                                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        6
                    )))
                        .bind_parameter_object(),)
                )
            );
            temporary!(
                __tmp_312 = std::slice::from_raw_parts(
                    c"z".as_ptr(),
                    (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            run_38(
                LvalueRef::bind(&mut __tmp_310),
                LvalueRef::bind(&mut __tmp_312),
            )
        }
    };
    {
        temporary!(__tmp_313: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_314: i32 = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_313,
                Constructor::construct(
                    &raw mut __tmp_313,
                    (
                        (&mut (CxxInitializerList::new(
                            &mut ([4, 2, 2, 1, 5, 3,]) as *const i32,
                            6
                        )))
                            .bind_parameter_object(),
                    )
                )
            );
            temporary!(__tmp_314 = 9);
            run_64(
                LvalueRef::bind(&mut __tmp_313),
                LvalueRef::bind(&mut __tmp_314),
            )
        }
    };
    0
}
pub unsafe fn find_first_of_52(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
                    Constructor::construct(it, ((first2).bind_lvalue_const(),))
                });
                'loop_: while NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (last2).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if (&(*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>)))
                            == (&(*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>)))
                        {
                            Constructor::construct(__return, ((first1).bind_rvalue(),));
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last1).bind_rvalue(),));
    return;
}
pub unsafe fn find_first_of_78(
    __return: *mut RandomAccessIterator<i32>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                    it,
                    ((first2).bind_lvalue_const(),)
                ));
                'loop_: while NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (last2).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                            as *mut i32))
                            == (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                                as *mut i32))
                        {
                            Constructor::construct(__return, ((first1).bind_rvalue(),));
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last1).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_45(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<Vec<libc::c_char>>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if (&(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>)))
            == (&(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)))
        {
            Constructor::construct(__return, ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_71(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            == (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr() as *mut i32))
        {
            Constructor::construct(__return, ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_46(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut pred: std_less_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<Vec<libc::c_char>>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if {
            let _a: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            let _b: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            std_less_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const pred ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
        } {
            Constructor::construct(__return, ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_72(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: std_less_void_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if {
            let _a: *mut i32 = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            let _b: *mut i32 = &mut (*((Indirection::indirection((&mut next).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            std_less_void_::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(&raw const pred),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            Constructor::construct(__return, ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_permutation_54(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut last2 : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ = first2 .clone() ;
    {
        object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
            Constructor::construct(it, ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_inc_8 ( LvalueRef::bind(&raw mut last2 ) , ) ;
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
            Constructor::construct(it, ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, RandomAccessIterator<Vec<libc::c_char>>, |other| {
                        Constructor::construct(other, ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>)))
                                == (&(*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>)))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                {
                    let mut other : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ = first2 .clone() ;
                    'loop_: while !({
                        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = & other ;
                        operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&last2))
                    }) {
                        'for_body: {
                            if (&( * ((std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_deref ( LvalueRef::bind(&raw const other ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) == (&( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) { difference .prefix_dec() ;
}
                        }
                        std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_inc_8 ( LvalueRef::bind(&raw mut other ) , ) ;
                    }
                }
                if (difference) != (0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_80(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut last2 : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = first2 .clone() ;
    {
        object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
            it,
            ((first1).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut last2 ) , ) ;
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
            it,
            ((first1).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, RandomAccessIterator<i32>, |other| {
                        Constructor::construct(other, ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                {
                    let mut other : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = first2 .clone() ;
                    'loop_: while !({
                        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & other ;
                        operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&last2))
                    }) {
                        'for_body: {
                            if   (   * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const other ) , ) ).as_ptr() as *mut i32 )   ) == (   * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut i32 )   )   { difference .prefix_dec() ;
}
                        }
                        std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut other ) , ) ;
                    }
                }
                if (difference) != (0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_55(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut difference: i64 = 0_i64;
    {
        object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
            Constructor::construct(it, ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_inc();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
            Constructor::construct(it, ((first2).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_dec();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    if (difference) != (0_i64) {
        return false;
    }
    {
        object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
            Constructor::construct(it, ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, RandomAccessIterator<Vec<libc::c_char>>, |other| {
                        Constructor::construct(other, ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>)))
                                == (&(*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>)))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                {
                    object!(other, RandomAccessIterator<Vec<libc::c_char>>, |other| {
                        Constructor::construct(other, ((first2).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last2).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>)))
                                == (&(*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>)))
                            {
                                difference.prefix_dec();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                if (difference) != (0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_81(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut difference: i64 = 0_i64;
    {
        object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
            it,
            ((first1).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_inc();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
            it,
            ((first2).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_dec();
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    if (difference) != (0_i64) {
        return false;
    }
    {
        object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
            it,
            ((first1).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, RandomAccessIterator<i32>, |other| {
                        Constructor::construct(other, ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                {
                    object!(other, RandomAccessIterator<i32>, |other| {
                        Constructor::construct(other, ((first2).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last2).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32))
                            {
                                difference.prefix_dec();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                if (difference) != (0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn search_47(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let s_first = s_first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let s_last = s_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while true {
        'for_body: {
            object!(it, RandomAccessIterator<Vec<libc::c_char>>, |it| {
                Constructor::construct(it, ((first).bind_lvalue_const(),))
            });
            {
                object!(s_it, RandomAccessIterator<Vec<libc::c_char>>, |s_it| {
                    Constructor::construct(s_it, ((s_first).bind_lvalue_const(),))
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (&mut s_it).bind_lvalue_const(),
                            (s_last).bind_lvalue_const(),
                        ) {
                            Constructor::construct(__return, ((first).bind_rvalue(),));
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (&mut it).bind_lvalue_const(),
                            (last).bind_lvalue_const(),
                        ) {
                            Constructor::construct(__return, ((last).bind_rvalue(),));
                            return;
                        }
                        if !((&(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>)))
                            == (&(*((Indirection::indirection((&mut s_it).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>))))
                        {
                            break 'loop_;
                        }
                        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                    }
                    PrefixIncrement::prefix_increment((&mut s_it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn search_73(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let s_first = s_first.as_ptr() as *mut RandomAccessIterator<i32>;
    let s_last = s_last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while true {
        'for_body: {
            object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                it,
                ((first).bind_lvalue_const(),)
            ));
            {
                object!(s_it, RandomAccessIterator<i32>, |s_it| {
                    Constructor::construct(s_it, ((s_first).bind_lvalue_const(),))
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (&mut s_it).bind_lvalue_const(),
                            (s_last).bind_lvalue_const(),
                        ) {
                            Constructor::construct(__return, ((first).bind_rvalue(),));
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (&mut it).bind_lvalue_const(),
                            (last).bind_lvalue_const(),
                        ) {
                            Constructor::construct(__return, ((last).bind_rvalue(),));
                            return;
                        }
                        if !((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut i32))
                            == (*((Indirection::indirection((&mut s_it).bind_lvalue_const()))
                                .as_ptr() as *mut i32)))
                        {
                            break 'loop_;
                        }
                        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                    }
                    PrefixIncrement::prefix_increment((&mut s_it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn search_n_49(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut n: i32,
    value: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *const Vec<libc::c_char>;
    if (n) <= (0) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if !((&(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>)))
            == (&(*value)))
        {
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            continue 'loop_;
        }
        object!(start, RandomAccessIterator<Vec<libc::c_char>>, |start| {
            Constructor::construct(start, ((first).bind_lvalue_const(),))
        });
        let mut found: i32 = 0;
        'loop_: while (NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )) && ((&(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>)))
            == (&(*value)))
        {
            found.prefix_inc();
            if (found) == (n) {
                Constructor::construct(__return, ((&mut start).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn search_n_75(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *const i32;
    if (n) <= (0) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if !((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            == (*value))
        {
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            continue 'loop_;
        }
        object!(start, RandomAccessIterator<i32>, |start| {
            Constructor::construct(start, ((first).bind_lvalue_const(),))
        });
        let mut found: i32 = 0;
        'loop_: while (NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )) && ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut i32))
            == (*value))
        {
            found.prefix_inc();
            if (found) == (n) {
                Constructor::construct(__return, ((&mut start).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn find_end_48(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let s_first = s_first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let s_last = s_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal(
        (s_first).bind_lvalue_const(),
        (s_last).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<Vec<libc::c_char>>, |result| {
        Constructor::construct(result, ((last).bind_lvalue_const(),))
    });
    'loop_: while true {
        object!(found, RandomAccessIterator<Vec<libc::c_char>>, |found| {
            temporary!(__tmp_315: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_316: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_317: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_318: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_315,
                    Constructor::construct(&raw mut __tmp_315, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_316,
                    Constructor::construct(&raw mut __tmp_316, ((last).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_317,
                    Constructor::construct(&raw mut __tmp_317, ((s_first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_318,
                    Constructor::construct(&raw mut __tmp_318, ((s_last).bind_lvalue_const(),))
                );
                search_47(
                    found,
                    ParameterObject::bind(&mut __tmp_315),
                    ParameterObject::bind(&mut __tmp_316),
                    ParameterObject::bind(&mut __tmp_317),
                    ParameterObject::bind(&mut __tmp_318),
                )
            }
        });
        if Cpp17EqualityComparable::is_equal(
            (&mut found).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            Constructor::construct(__return, ((&mut result).bind_rvalue(),));
            return;
        }
        CopyAssignable::copy_assign(
            (&mut result).bind_lvalue(),
            (&mut found).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign((first).bind_lvalue(), (&mut found).bind_lvalue_const())
            .as_ptr();
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn find_end_74(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let s_first = s_first.as_ptr() as *mut RandomAccessIterator<i32>;
    let s_last = s_last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal(
        (s_first).bind_lvalue_const(),
        (s_last).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<i32>, |result| {
        Constructor::construct(result, ((last).bind_lvalue_const(),))
    });
    'loop_: while true {
        object!(found, RandomAccessIterator<i32>, |found| {
            temporary!(__tmp_319: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_320: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_321: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_322: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_319,
                    Constructor::construct(&raw mut __tmp_319, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_320,
                    Constructor::construct(&raw mut __tmp_320, ((last).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_321,
                    Constructor::construct(&raw mut __tmp_321, ((s_first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_322,
                    Constructor::construct(&raw mut __tmp_322, ((s_last).bind_lvalue_const(),))
                );
                search_73(
                    found,
                    ParameterObject::bind(&mut __tmp_319),
                    ParameterObject::bind(&mut __tmp_320),
                    ParameterObject::bind(&mut __tmp_321),
                    ParameterObject::bind(&mut __tmp_322),
                )
            }
        });
        if Cpp17EqualityComparable::is_equal(
            (&mut found).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            Constructor::construct(__return, ((&mut result).bind_rvalue(),));
            return;
        }
        CopyAssignable::copy_assign(
            (&mut result).bind_lvalue(),
            (&mut found).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign((first).bind_lvalue(), (&mut found).bind_lvalue_const())
            .as_ptr();
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn search_50(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let searcher =  searcher.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__  ;
    {
        temporary!(__tmp_324: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_325: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_323: (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) = ZeroInitialization::zero_init());
        Constructor::construct( __return , ((& mut ( *temporary!(__tmp_323,   { temporary!(__tmp_324, Constructor::construct( &raw mut __tmp_324 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_325, Constructor::construct( &raw mut __tmp_325 , ((last ).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_323 , ParameterObject::bind(& mut __tmp_324) , ParameterObject::bind(& mut __tmp_325) , ) }   )   ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_51(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ >>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let searcher =  searcher.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__  ;
    {
        temporary!(__tmp_327: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_328: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_326: (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) = ZeroInitialization::zero_init());
        Constructor::construct( __return , ((& mut ( *temporary!(__tmp_326,   { temporary!(__tmp_327, Constructor::construct( &raw mut __tmp_327 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_328, Constructor::construct( &raw mut __tmp_328 , ((last ).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_326 , ParameterObject::bind(& mut __tmp_327) , ParameterObject::bind(& mut __tmp_328) , ) }   )   ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_76(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let searcher =  searcher.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__  ;
    {
        temporary!(__tmp_330: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_331: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_329: (RandomAccessIterator<i32>, RandomAccessIterator<i32>) = ZeroInitialization::zero_init());
        Constructor::construct( __return , ((& mut ( *temporary!(__tmp_329,   { temporary!(__tmp_330, Constructor::construct( &raw mut __tmp_330 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_331, Constructor::construct( &raw mut __tmp_331 , ((last ).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_329 , ParameterObject::bind(& mut __tmp_330) , ParameterObject::bind(& mut __tmp_331) , ) }   )   ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_77(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ >>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let searcher =  searcher.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__  ;
    {
        temporary!(__tmp_333: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_334: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_332: (RandomAccessIterator<i32>, RandomAccessIterator<i32>) = ZeroInitialization::zero_init());
        Constructor::construct( __return , ((& mut ( *temporary!(__tmp_332,   { temporary!(__tmp_333, Constructor::construct( &raw mut __tmp_333 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_334, Constructor::construct( &raw mut __tmp_334 , ((last ).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_332 , ParameterObject::bind(& mut __tmp_333) , ParameterObject::bind(& mut __tmp_334) , ) }   )   ).0 ).bind_rvalue(),))
    };
    return;
}pub unsafe fn unique_copy_of_90 ( first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , mut pred : cpp2rust_library_equal_elements , mut _a4 : ForwardIteratorTag , ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    object!(kept, RandomAccessIterator<Vec<libc::c_char>>, |kept| {
        Constructor::construct(kept, ((first).bind_lvalue_const(),))
    });
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                let _a: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((&mut kept).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                let _b: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                cpp2rust_library_equal_elements :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const pred ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
            }) {
                CopyAssignable::copy_assign((&mut kept).bind_lvalue(), (first).bind_lvalue_const())
                    .as_ptr();
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) , ) ;
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn unique_copy_of_91(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut pred: cpp2rust_library_equal_elements,
    mut _a4: ForwardIteratorTag,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    object!(kept, RandomAccessIterator<i32>, |kept| {
        Constructor::construct(kept, ((first).bind_lvalue_const(),))
    });
    std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
    std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(LvalueRef::bind(
        &raw mut out,
    ));
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                let _a: *mut i32 =
                    &mut (*((Indirection::indirection((&mut kept).bind_lvalue_const())).as_ptr()
                        as *mut i32));
                let _b: *mut i32 = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                cpp2rust_library_equal_elements::operator_call_1_int_ref_int_ref(
                    LvalueRef::bind(&raw const pred),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            }) {
                CopyAssignable::copy_assign((&mut kept).bind_lvalue(), (first).bind_lvalue_const())
                    .as_ptr();
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut out),
                );
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_equal_elements {
    __empty: EmptyObject,
}
impl cpp2rust_library_equal_elements {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = this.as_ptr() as *const cpp2rust_library_equal_elements;
        let a = a.as_ptr() as *mut Vec<libc::c_char>;
        let b = b.as_ptr() as *mut Vec<libc::c_char>;
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *const cpp2rust_library_equal_elements;
        let a = a.as_ptr() as *mut i32;
        let b = b.as_ptr() as *mut i32;
        return (*a) == (*b);
    }
}pub unsafe fn unique_copy_92 ( first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , mut pred : cpp2rust_library_equal_elements , ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return out;
    }
    return {
        temporary!(__tmp_335: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_336: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_335,
                Constructor::construct(&raw mut __tmp_335, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_336,
                Constructor::construct(&raw mut __tmp_336, ((last).bind_lvalue_const(),))
            );
            unique_copy_of_90(
                ParameterObject::bind(&mut __tmp_335),
                ParameterObject::bind(&mut __tmp_336),
                out,
                pred,
                ForwardIteratorTag,
            )
        }
    };
}
pub unsafe fn unique_copy_93(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut pred: cpp2rust_library_equal_elements,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return out;
    }
    return {
        temporary!(__tmp_337: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_338: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_337,
                Constructor::construct(&raw mut __tmp_337, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_338,
                Constructor::construct(&raw mut __tmp_338, ((last).bind_lvalue_const(),))
            );
            unique_copy_of_91(
                ParameterObject::bind(&mut __tmp_337),
                ParameterObject::bind(&mut __tmp_338),
                out,
                pred,
                ForwardIteratorTag,
            )
        }
    };
}pub unsafe fn unique_copy_44 ( first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_339: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_340: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_339,
                Constructor::construct(&raw mut __tmp_339, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_340,
                Constructor::construct(&raw mut __tmp_340, ((last).bind_lvalue_const(),))
            );
            unique_copy_92(
                ParameterObject::bind(&mut __tmp_339),
                ParameterObject::bind(&mut __tmp_340),
                out,
                <cpp2rust_library_equal_elements>::default(),
            )
        };
    };
}
pub unsafe fn unique_copy_70(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_341: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_342: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_341,
                Constructor::construct(&raw mut __tmp_341, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_342,
                Constructor::construct(&raw mut __tmp_342, ((last).bind_lvalue_const(),))
            );
            unique_copy_93(
                ParameterObject::bind(&mut __tmp_341),
                ParameterObject::bind(&mut __tmp_342),
                out,
                <cpp2rust_library_equal_elements>::default(),
            )
        };
    };
}
pub unsafe fn is_sorted_until_43(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<Vec<libc::c_char>>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            )) {
                Constructor::construct(__return, ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_until_69(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                Constructor::construct(__return, ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_42(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    return {
        temporary!(__tmp_344: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_345: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_343: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_343, {
                temporary!(
                    __tmp_344,
                    Constructor::construct(&raw mut __tmp_344, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_345,
                    Constructor::construct(&raw mut __tmp_345, ((last).bind_lvalue_const(),))
                );
                is_sorted_until_43(
                    &raw mut __tmp_343,
                    ParameterObject::bind(&mut __tmp_344),
                    ParameterObject::bind(&mut __tmp_345),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn is_sorted_68(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_347: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_348: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_346: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_346, {
                temporary!(
                    __tmp_347,
                    Constructor::construct(&raw mut __tmp_347, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_348,
                    Constructor::construct(&raw mut __tmp_348, ((last).bind_lvalue_const(),))
                );
                is_sorted_until_69(
                    &raw mut __tmp_346,
                    ParameterObject::bind(&mut __tmp_347),
                    ParameterObject::bind(&mut __tmp_348),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn heap_rise_94(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Vec<libc::c_char>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(libcc2rs::is_lt(StrongOrdering::from(
            (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .compare_chars((*value).chars()),
        ))) {
            break;
        }
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_349, __tmp_350) => {
                (*__tmp_349) = std::mem::replace(&mut (*__tmp_350), vec![0]);
            }
        };
        hole = parent;
    }
    match (Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr() as *mut Vec<libc::c_char>,)
    {
        (__tmp_351,) => {
            (*__tmp_351) = std::mem::replace(&mut (*value), vec![0]);
        }
    };
}
pub unsafe fn heap_rise_95(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<i32>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*value))
        {
            break;
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = parent;
    }
    (*Subscripting::subscripting(
        (first).bind_lvalue_const(),
        (&(hole as isize)).bind_lvalue_const(),
    )
    .as_ptr()) = *value;
}
pub unsafe fn heap_adjust_96(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Vec<libc::c_char>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let value = value.as_ptr() as *mut Vec<libc::c_char>;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if libcc2rs::is_lt(StrongOrdering::from(
            (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .compare_chars(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .chars(),
            ),
        )) {
            child.prefix_dec();
        }
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_352, __tmp_353) => {
                (*__tmp_352) = std::mem::replace(&mut (*__tmp_353), vec![0]);
            }
        };
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(hole as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_354, __tmp_355) => {
                (*__tmp_354) = std::mem::replace(&mut (*__tmp_355), vec![0]);
            }
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_356: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_356,
                Constructor::construct(&raw mut __tmp_356, ((first).bind_lvalue_const(),))
            );
            heap_rise_94(
                ParameterObject::bind(&mut __tmp_356),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn heap_adjust_97(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<i32>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let value = value.as_ptr() as *mut i32;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr())
        {
            child.prefix_dec();
        }
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(child as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_357: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_357,
                Constructor::construct(&raw mut __tmp_357, ((first).bind_lvalue_const(),))
            );
            heap_rise_95(
                ParameterObject::bind(&mut __tmp_357),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn pop_heap_98(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        let mut value: Vec<libc::c_char> = std::mem::replace(
            &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const(),
            )
            .as_ptr()),
            vec![0],
        );
        let _dtor_value = DestroyGuard::new(&raw mut value);
        match (
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
            Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr() as *mut Vec<libc::c_char>,
        ) {
            (__tmp_358, __tmp_359) => {
                (*__tmp_358) = std::mem::replace(&mut (*__tmp_359), vec![0]);
            }
        };
        {
            temporary!(__tmp_360: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_360,
                    Constructor::construct(&raw mut __tmp_360, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_96(
                    ParameterObject::bind(&mut __tmp_360),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn pop_heap_99(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        let mut value: i32 = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr();
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&((n) - (1_isize))).bind_lvalue_const(),
        )
        .as_ptr()) = *Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(0_isize)).bind_lvalue_const(),
        )
        .as_ptr();
        {
            temporary!(__tmp_361: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_361,
                    Constructor::construct(&raw mut __tmp_361, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_97(
                    ParameterObject::bind(&mut __tmp_361),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn make_heap_100(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = (n) / (2_isize);
        'loop_: while (i) > (0_isize) {
            i.prefix_dec();
            let mut value: Vec<libc::c_char> = std::mem::replace(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(i)).bind_lvalue_const(),
                )
                .as_ptr()),
                vec![0],
            );
            let _dtor_value = DestroyGuard::new(&raw mut value);
            {
                temporary!(__tmp_362: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_362,
                        Constructor::construct(&raw mut __tmp_362, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_96(
                        ParameterObject::bind(&mut __tmp_362),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn make_heap_101(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = (n) / (2_isize);
        'loop_: while (i) > (0_isize) {
            i.prefix_dec();
            let mut value: i32 = *Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(i)).bind_lvalue_const(),
            )
            .as_ptr();
            {
                temporary!(__tmp_363: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_363,
                        Constructor::construct(&raw mut __tmp_363, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_97(
                        ParameterObject::bind(&mut __tmp_363),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn sort_heap_102(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_364: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_365: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_364,
                        Constructor::construct(&raw mut __tmp_364, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_365,
                        Constructor::construct(&raw mut __tmp_365, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_98(
                        ParameterObject::bind(&mut __tmp_364),
                        ParameterObject::bind(&mut __tmp_365),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_103(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_366: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_367: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_366,
                        Constructor::construct(&raw mut __tmp_366, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_367,
                        Constructor::construct(&raw mut __tmp_367, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_99(
                        ParameterObject::bind(&mut __tmp_366),
                        ParameterObject::bind(&mut __tmp_367),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn is_heap_until_41(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = 1_isize;
        'loop_: while (i) < (n) {
            'for_body: {
                if libcc2rs::is_lt(StrongOrdering::from(
                    (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(((i) - (1_isize)) / (2_isize))).bind_lvalue_const(),
                    )
                    .as_ptr())
                    .compare_chars(
                        (*Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(i)).bind_lvalue_const(),
                        )
                        .as_ptr())
                        .chars(),
                    ),
                )) {
                    Addition::addition(
                        __return,
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    );
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_heap_until_67(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = 1_isize;
        'loop_: while (i) < (n) {
            'for_body: {
                if (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((i) - (1_isize)) / (2_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                    < (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    )
                    .as_ptr())
                {
                    Addition::addition(
                        __return,
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    );
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_heap_40(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    return {
        temporary!(__tmp_369: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_370: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_368: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_368, {
                temporary!(
                    __tmp_369,
                    Constructor::construct(&raw mut __tmp_369, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_370,
                    Constructor::construct(&raw mut __tmp_370, ((last).bind_lvalue_const(),))
                );
                is_heap_until_41(
                    &raw mut __tmp_368,
                    ParameterObject::bind(&mut __tmp_369),
                    ParameterObject::bind(&mut __tmp_370),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn is_heap_66(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_372: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_373: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_371: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_371, {
                temporary!(
                    __tmp_372,
                    Constructor::construct(&raw mut __tmp_372, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_373,
                    Constructor::construct(&raw mut __tmp_373, ((last).bind_lvalue_const(),))
                );
                is_heap_until_67(
                    &raw mut __tmp_371,
                    ParameterObject::bind(&mut __tmp_372),
                    ParameterObject::bind(&mut __tmp_373),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn partial_sort_copy_39(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let out = out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let out_last = out_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    object!(middle, RandomAccessIterator<Vec<libc::c_char>>, |middle| {
        Constructor::construct(middle, ((out).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut middle).bind_lvalue_const(),
        (out_last).bind_lvalue_const(),
    )) {
        'for_body: {
            match (
                ((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>,
                ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>,
            ) {
                (__tmp_374, __tmp_375) => {
                    (*__tmp_374) = (*__tmp_375).clone();
                }
            };
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_376: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_377: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_376,
                Constructor::construct(&raw mut __tmp_376, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_377,
                Constructor::construct(&raw mut __tmp_377, ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_100(
                ParameterObject::bind(&mut __tmp_376),
                ParameterObject::bind(&mut __tmp_377),
            )
        }
    };
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            )) {
                let mut value: Vec<libc::c_char> =
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .clone();
                let _dtor_value = DestroyGuard::new(&raw mut value);
                {
                    temporary!(__tmp_378: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_378,
                            Constructor::construct(
                                &raw mut __tmp_378,
                                ((out).bind_lvalue_const(),)
                            )
                        );
                        let _hole: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (&mut middle).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        let _n: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (out).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        heap_adjust_96(
                            ParameterObject::bind(&mut __tmp_378),
                            _hole,
                            _n,
                            LvalueRef::bind(&mut value),
                        )
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    {
        temporary!(__tmp_379: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_380: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_379,
                Constructor::construct(&raw mut __tmp_379, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_380,
                Constructor::construct(&raw mut __tmp_380, ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_102(
                ParameterObject::bind(&mut __tmp_379),
                ParameterObject::bind(&mut __tmp_380),
            )
        }
    };
    Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sort_copy_65(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    out_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let out = out.as_ptr() as *mut RandomAccessIterator<i32>;
    let out_last = out_last.as_ptr() as *mut RandomAccessIterator<i32>;
    object!(middle, RandomAccessIterator<i32>, |middle| {
        Constructor::construct(middle, ((out).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut middle).bind_lvalue_const(),
        (out_last).bind_lvalue_const(),
    )) {
        'for_body: {
            (*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut i32)) =
                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32);
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_381: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_382: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_381,
                Constructor::construct(&raw mut __tmp_381, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_382,
                Constructor::construct(&raw mut __tmp_382, ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_101(
                ParameterObject::bind(&mut __tmp_381),
                ParameterObject::bind(&mut __tmp_382),
            )
        }
    };
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                let mut value: i32 =
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32);
                {
                    temporary!(__tmp_383: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_383,
                            Constructor::construct(
                                &raw mut __tmp_383,
                                ((out).bind_lvalue_const(),)
                            )
                        );
                        let _hole: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (&mut middle).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        let _n: i64 = ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (out).bind_lvalue_const(),
                            );
                            __r
                        }) as i64;
                        heap_adjust_97(
                            ParameterObject::bind(&mut __tmp_383),
                            _hole,
                            _n,
                            LvalueRef::bind(&mut value),
                        )
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    {
        temporary!(__tmp_384: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_385: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_384,
                Constructor::construct(&raw mut __tmp_384, ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_385,
                Constructor::construct(&raw mut __tmp_385, ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_103(
                ParameterObject::bind(&mut __tmp_384),
                ParameterObject::bind(&mut __tmp_385),
            )
        }
    };
    Constructor::construct(__return, ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn min_60(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
    let mut result: *const Vec<libc::c_char> = (*list).begin();
    {
        let mut it: *const Vec<libc::c_char> = (*list).begin();
        'loop_: while (it) != ((*list).end()) {
            'for_body: {
                if libcc2rs::is_lt(StrongOrdering::from((*it).compare_chars((*result).chars()))) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((*result).clone());
    return;
}
pub unsafe fn min_86(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while (it) != ((*list).end()) {
            'for_body: {
                if (*it) < (*result) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return *result;
}
pub unsafe fn minmax_62(
    __return: *mut (
        LvalueRef<Const<Vec<libc::c_char>>>,
        LvalueRef<Const<Vec<libc::c_char>>>,
    ),
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let a = a.as_ptr() as *const Vec<libc::c_char>;
    let b = b.as_ptr() as *const Vec<libc::c_char>;
    if libcc2rs::is_lt(StrongOrdering::from((*b).compare_chars((*a).chars()))) {
        __return.write(((b).bind_lvalue_const(), (a).bind_lvalue_const()));
        return;
    }
    __return.write(((a).bind_lvalue_const(), (b).bind_lvalue_const()));
    return;
}
pub unsafe fn minmax_88(
    __return: *mut (LvalueRef<Const<i32>>, LvalueRef<Const<i32>>),
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    if (*b) < (*a) {
        __return.write(((b).bind_lvalue_const(), (a).bind_lvalue_const()));
        return;
    }
    __return.write(((a).bind_lvalue_const(), (b).bind_lvalue_const()));
    return;
}
pub unsafe fn minmax_63(
    __return: *mut (Vec<libc::c_char>, Vec<libc::c_char>),
    list: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
) {
    let list = list.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
    object!(
        result,
        (*const Vec<libc::c_char>, *const Vec<libc::c_char>),
        |result| ({
            let _first: *const Vec<libc::c_char> = (*list).begin();
            let _last: *const Vec<libc::c_char> = (*list).end();
            minmax_element_104(result, _first, _last)
        })
    );
    __return.write(((*(result).0).clone(), (*(result).1).clone()));
    return;
}
pub unsafe fn minmax_89(__return: *mut (i32, i32), list: ParameterObject<CxxInitializerList<i32>>) {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    object!(result, (*const i32, *const i32), |result| ({
        let _first: *const i32 = (*list).begin();
        let _last: *const i32 = (*list).end();
        minmax_element_105(result, _first, _last)
    }));
    __return.write((*(result).0, *(result).1));
    return;
}
pub unsafe fn clamp_61(
    value: LvalueRef<Const<Vec<libc::c_char>>>,
    low: LvalueRef<Const<Vec<libc::c_char>>>,
    high: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let value = value.as_ptr() as *const Vec<libc::c_char>;
    let low = low.as_ptr() as *const Vec<libc::c_char>;
    let high = high.as_ptr() as *const Vec<libc::c_char>;
    return LvalueRef::bind(
        if libcc2rs::is_lt(StrongOrdering::from((*value).compare_chars((*low).chars()))) {
            low
        } else {
            if libcc2rs::is_lt(StrongOrdering::from(
                (*high).compare_chars((*value).chars()),
            )) {
                high
            } else {
                value
            }
        },
    );
}
pub unsafe fn clamp_87(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = value.as_ptr() as *const i32;
    let low = low.as_ptr() as *const i32;
    let high = high.as_ptr() as *const i32;
    return LvalueRef::bind(if (*value) < (*low) {
        low
    } else {
        if (*high) < (*value) { high } else { value }
    });
}
pub unsafe fn min_element_56(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<Vec<libc::c_char>>, |result| {
        Constructor::construct(result, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            )) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_82(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<i32>, |result| {
        Constructor::construct(result, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut i32))
            {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn minmax_element_57(
    __return: *mut (
        RandomAccessIterator<Vec<libc::c_char>>,
        RandomAccessIterator<Vec<libc::c_char>>,
    ),
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    object!(low, RandomAccessIterator<Vec<libc::c_char>>, |low| {
        Constructor::construct(low, ((first).bind_lvalue_const(),))
    });
    object!(high, RandomAccessIterator<Vec<libc::c_char>>, |high| {
        Constructor::construct(high, ((first).bind_lvalue_const(),))
    });
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    if libcc2rs::is_lt(StrongOrdering::from(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
            as *mut Vec<libc::c_char>))
            .compare_chars(
                (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .chars(),
            ),
    )) {
        CopyAssignable::copy_assign((&mut low).bind_lvalue(), (first).bind_lvalue_const()).as_ptr();
    } else {
        CopyAssignable::copy_assign((&mut high).bind_lvalue(), (first).bind_lvalue_const())
            .as_ptr();
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(next, RandomAccessIterator<Vec<libc::c_char>>, |next| {
                Constructor::construct(next, ((first).bind_lvalue_const(),))
            });
            PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
            if Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                if libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )) {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                } else if !(libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                ))) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                break 'loop_;
            }
            if libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            )) {
                if libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )) {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !(libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                ))) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            } else {
                if libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )) {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !(libcc2rs::is_lt(StrongOrdering::from(
                    (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                ))) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(((low).clone(), (high).clone()));
    return;
}
pub unsafe fn minmax_element_83(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    object!(
        low,
        RandomAccessIterator<i32>,
        |low| Constructor::construct(low, ((first).bind_lvalue_const(),))
    );
    object!(high, RandomAccessIterator<i32>, |high| {
        Constructor::construct(high, ((first).bind_lvalue_const(),))
    });
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
        < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr() as *mut i32))
    {
        CopyAssignable::copy_assign((&mut low).bind_lvalue(), (first).bind_lvalue_const()).as_ptr();
    } else {
        CopyAssignable::copy_assign((&mut high).bind_lvalue(), (first).bind_lvalue_const())
            .as_ptr();
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(next, RandomAccessIterator<i32>, |next| {
                Constructor::construct(next, ((first).bind_lvalue_const(),))
            });
            PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
            if Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                } else if !((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                break 'loop_;
            }
            if (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                if (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            } else {
                if (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(((low).clone(), (high).clone()));
    return;
}
pub unsafe fn minmax_element_104(
    __return: *mut (*const Vec<libc::c_char>, *const Vec<libc::c_char>),
    mut first: *const Vec<libc::c_char>,
    mut last: *const Vec<libc::c_char>,
) {
    let mut low: *const Vec<libc::c_char> = first;
    let mut high: *const Vec<libc::c_char> = first;
    if (first) == (last) {
        __return.write((low, high));
        return;
    }
    first.prefix_inc();
    if (first) == (last) {
        __return.write((low, high));
        return;
    }
    if libcc2rs::is_lt(StrongOrdering::from((*first).compare_chars((*low).chars()))) {
        low = first;
    } else {
        high = first;
    }
    first.prefix_inc();
    'loop_: while (first) != (last) {
        'for_body: {
            let mut next: *const Vec<libc::c_char> = first;
            next.prefix_inc();
            if (next) == (last) {
                if libcc2rs::is_lt(StrongOrdering::from((*first).compare_chars((*low).chars()))) {
                    low = first;
                } else if !(libcc2rs::is_lt(StrongOrdering::from(
                    (*first).compare_chars((*high).chars()),
                ))) {
                    high = first;
                }
                break 'loop_;
            }
            if libcc2rs::is_lt(StrongOrdering::from(
                (*next).compare_chars((*first).chars()),
            )) {
                if libcc2rs::is_lt(StrongOrdering::from((*next).compare_chars((*low).chars()))) {
                    low = next;
                }
                if !(libcc2rs::is_lt(StrongOrdering::from(
                    (*first).compare_chars((*high).chars()),
                ))) {
                    high = first;
                }
            } else {
                if libcc2rs::is_lt(StrongOrdering::from((*first).compare_chars((*low).chars()))) {
                    low = first;
                }
                if !(libcc2rs::is_lt(StrongOrdering::from((*next).compare_chars((*high).chars()))))
                {
                    high = next;
                }
            }
            first = next;
        }
        first.prefix_inc();
    }
    __return.write((low, high));
    return;
}
pub unsafe fn minmax_element_105(
    __return: *mut (*const i32, *const i32),
    mut first: *const i32,
    mut last: *const i32,
) {
    let mut low: *const i32 = first;
    let mut high: *const i32 = first;
    if (first) == (last) {
        __return.write((low, high));
        return;
    }
    first.prefix_inc();
    if (first) == (last) {
        __return.write((low, high));
        return;
    }
    if (*first) < (*low) {
        low = first;
    } else {
        high = first;
    }
    first.prefix_inc();
    'loop_: while (first) != (last) {
        'for_body: {
            let mut next: *const i32 = first;
            next.prefix_inc();
            if (next) == (last) {
                if (*first) < (*low) {
                    low = first;
                } else if !((*first) < (*high)) {
                    high = first;
                }
                break 'loop_;
            }
            if (*next) < (*first) {
                if (*next) < (*low) {
                    low = next;
                }
                if !((*first) < (*high)) {
                    high = first;
                }
            } else {
                if (*first) < (*low) {
                    low = first;
                }
                if !((*next) < (*high)) {
                    high = next;
                }
            }
            first = next;
        }
        first.prefix_inc();
    }
    __return.write((low, high));
    return;
}
pub unsafe fn lexicographical_compare_58(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                (first1).bind_lvalue_const(),
                (last1).bind_lvalue_const(),
            )) || (libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            ))) {
                return true;
            }
            if libcc2rs::is_lt(StrongOrdering::from(
                (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))
                    .compare_chars(
                        (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .chars(),
                    ),
            )) {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn lexicographical_compare_84(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                (first1).bind_lvalue_const(),
                (last1).bind_lvalue_const(),
            )) || ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return true;
            }
            if (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn lexicographical_compare_three_way_106(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        'for_body: {
            let mut order: libcc2rs::StrongOrdering = {
                let _t_: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                let _u_: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                std_compare_three_way :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const comp ) , LvalueRef ::bind ( _t_ ) , LvalueRef ::bind ( _u_ ) , )
            };
            if !(libcc2rs::is_eq(order)) {
                return order;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return if NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        libcc2rs::STRONG_ORDERING_GREATER
    } else {
        if NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_EQUAL
        }
    };
}
pub unsafe fn lexicographical_compare_three_way_107(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        'for_body: {
            let mut order: libcc2rs::StrongOrdering = {
                let _t_: *mut i32 = &mut (*((Indirection::indirection((first1).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                let _u_: *mut i32 = &mut (*((Indirection::indirection((first2).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                std_compare_three_way::operator_call_1_int_ref_int_ref(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_t_),
                    LvalueRef::bind(_u_),
                )
            };
            if !(libcc2rs::is_eq(order)) {
                return order;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return if NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        libcc2rs::STRONG_ORDERING_GREATER
    } else {
        if NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            libcc2rs::STRONG_ORDERING_LESS
        } else {
            libcc2rs::STRONG_ORDERING_EQUAL
        }
    };
}
pub unsafe fn lexicographical_compare_three_way_59(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_386: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_387: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_388: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_389: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_386,
                Constructor::construct(&raw mut __tmp_386, ((first1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_387,
                Constructor::construct(&raw mut __tmp_387, ((last1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_388,
                Constructor::construct(&raw mut __tmp_388, ((first2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_389,
                Constructor::construct(&raw mut __tmp_389, ((last2).bind_lvalue_const(),))
            );
            lexicographical_compare_three_way_106(
                ParameterObject::bind(&mut __tmp_386),
                ParameterObject::bind(&mut __tmp_387),
                ParameterObject::bind(&mut __tmp_388),
                ParameterObject::bind(&mut __tmp_389),
                <std_compare_three_way>::default(),
            )
        };
    };
}
pub unsafe fn lexicographical_compare_three_way_85(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_390: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_391: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_392: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_393: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_390,
                Constructor::construct(&raw mut __tmp_390, ((first1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_391,
                Constructor::construct(&raw mut __tmp_391, ((last1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_392,
                Constructor::construct(&raw mut __tmp_392, ((first2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_393,
                Constructor::construct(&raw mut __tmp_393, ((last2).bind_lvalue_const(),))
            );
            lexicographical_compare_three_way_107(
                ParameterObject::bind(&mut __tmp_390),
                ParameterObject::bind(&mut __tmp_391),
                ParameterObject::bind(&mut __tmp_392),
                ParameterObject::bind(&mut __tmp_393),
                <std_compare_three_way>::default(),
            )
        };
    };
}pub unsafe fn vector_rbegin_53 ( self_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______{
    let self_ = self_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    {
        temporary!(__tmp_394: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_394 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rbegin_79(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_395: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_395 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i64) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i64) > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i64) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type IndirectionResult = LvalueRef<(i32, i64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i64)> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut (i32, i64))),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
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
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
