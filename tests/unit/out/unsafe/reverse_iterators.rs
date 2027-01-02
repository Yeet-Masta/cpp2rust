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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    base_: RandomAccessIterator<libc::c_char>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let base = base.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<libc::c_char>> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        object!(position, RandomAccessIterator<libc::c_char>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &(*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *const libc::c_char)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
        SubtractionAssignment::subtraction_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<i32 >> { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ; object!(position,  RandomAccessIterator<i32>  , |position| Constructor::construct( position , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *const i32 ) ) ) ;
} pub unsafe fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ; { temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init(); std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_0, Subtraction::subtraction( &raw mut __tmp_0 , (& ( * this ) . base_ ).bind_lvalue_const(), (&(n )).bind_lvalue_const()) )) ) ;
__v } } ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *const i32 ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).base_).write(RandomAccessIterator::default());
    }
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
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<i32> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        return LvalueRef::bind({
            temporary!(__tmp_1: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
            & mut ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_1 =   std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_add ( LvalueRef::bind(&raw const ( * this ) ) , n , )   ) ) ) ) , ) ).as_ptr() as *mut i32 ) )
        });
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ( * this ) .clone() ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return old.clone();
    }    pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_dec_11 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ( * this ) .clone() ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return old.clone();
    }    pub unsafe fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        {
            temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_2, Subtraction::subtraction( &raw mut __tmp_2 , (& ( * this ) . base_ ).bind_lvalue_const(), (&(n )).bind_lvalue_const()) )) ) ;
                __v
            };
        };
    }    pub unsafe fn operator_sub ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        {
            temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_3, Addition::addition( &raw mut __tmp_3 , (& ( * this ) . base_ ).bind_lvalue_const(), (&(n )).bind_lvalue_const()) )) ) ;
                __v
            };
        };
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        SubtractionAssignment::subtraction_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_sub_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        AdditionAssignment::addition_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_int_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_int_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *mut i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = this.as_ptr() as *const std_reverse_iterator_int_ptr_;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_reverse_iterator_int_ptr_;
        let mut position: *mut i32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&mut (*position));
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_4, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_4 , ) )).bind_lvalue_const(), (temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_6, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_6 , ) )).bind_lvalue_const(), (temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_7 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_2(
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
        temporary!(__tmp_8: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_8, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_8 , ) )).bind_lvalue_const(), (temporary!(__tmp_9, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_9 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_lt_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        LessThanComparable::is_less((temporary!(__tmp_10, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_10 , ) )).bind_lvalue_const(), (temporary!(__tmp_11, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_11 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_gt_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        LessThanComparable::is_less((temporary!(__tmp_12, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_12 , ) )).bind_lvalue_const(), (temporary!(__tmp_13, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_13 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_le_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ! (   LessThanComparable::is_less((temporary!(__tmp_14, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_14 , ) )).bind_lvalue_const(), (temporary!(__tmp_15, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_15 , ) )).bind_lvalue_const())   )
    };
}
pub unsafe fn operator_ge_6(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ! (   LessThanComparable::is_less((temporary!(__tmp_16, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_16 , ) )).bind_lvalue_const(), (temporary!(__tmp_17, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_17 , ) )).bind_lvalue_const())   )
    };
}
pub unsafe fn operator_sub_7(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_19, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_19 , ) ) as *const RandomAccessIterator<i32>  ,  temporary!(__tmp_21, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_21 , ) ) as *const RandomAccessIterator<i32>  ,) { (__tmp_18, __tmp_20,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_18 ).bind_lvalue_const(), (__tmp_20 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn operator_sub_8(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> isize {
    let a = a.as_ptr() as *const std_reverse_iterator_int_ptr_;
    let b = b.as_ptr() as *const std_reverse_iterator_int_ptr_;
    return ((std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*b))) as usize)
        .wrapping_sub(
            std_reverse_iterator_int_ptr_::base(LvalueRef::bind(&raw const (*a))) as usize,
        )
        .cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
}
pub unsafe fn operator_sub_9(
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
        temporary!(__tmp_23: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_23, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_23 , ) ) as *const RandomAccessIterator<libc::c_char>  ,  temporary!(__tmp_25, std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_25 , ) ) as *const RandomAccessIterator<libc::c_char>  ,) { (__tmp_22, __tmp_24,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_22 ).bind_lvalue_const(), (__tmp_24 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn make_reverse_iterator_10(mut it: *mut i32) -> std_reverse_iterator_int_ptr_ {
    return {
        let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_int_ptr_::constructor_2(&raw mut __v, it);
        __v
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3, 4,]) as *const i32, 4)))
                .bind_parameter_object(),
        )
    ));
    let mut digits: i32 = 0;
    {
        let mut it : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = vector_rbegin_11 ( LvalueRef ::bind ( & mut v ) , ) ;
        'loop_: while {
            temporary!(__tmp_26: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
            {
                let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & it ;
                temporary!(__tmp_26 = vector_rend_12(LvalueRef::bind(&mut v),));
                operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_26))
            }
        } {
            'for_body: {
                digits =   (   ( digits ) * ( 10 )   ) + (   * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *mut i32 )   )   ;
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    {
        temporary!(__tmp_28: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_27: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        assert!( (   ( digits ) == ( 4321 )   ) && (   (   * ((std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_27 =   std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_add ( LvalueRef::bind(& ( * (temporary!(__tmp_28 = vector_crbegin_13 ( LvalueRef ::bind ( & v ) , ) ) ) ) ) , 1_isize , )   ) ) ) ) , ) ).as_ptr() as *const i32 )   ) == ( 3 )   ) && (   (   * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_index ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = vector_rbegin_11 ( LvalueRef ::bind ( & mut v ) , ) ) ) ) ) , 2_isize , ) ).as_ptr() as *mut i32 )   ) == ( 2 )   )  )
    };
    {
        temporary!(__tmp_30: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_30 = vector_rend_12(LvalueRef::bind(&mut v),));
                temporary!(__tmp_31 = vector_rbegin_11(LvalueRef::bind(&mut v),));
                operator_sub_7(
                    LvalueRef::bind(&mut __tmp_30),
                    LvalueRef::bind(&mut __tmp_31),
                )
            }) == (4_isize))
                && ({
                    temporary!(__tmp_32 = vector_rbegin_11(LvalueRef::bind(&mut v),));
                    temporary!(__tmp_33 = vector_rend_12(LvalueRef::bind(&mut v),));
                    operator_lt_3(
                        LvalueRef::bind(&mut __tmp_32),
                        LvalueRef::bind(&mut __tmp_33),
                    )
                })
        )
    };
    {
        temporary!(__tmp_34: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_34 = vector_rbegin_11 ( LvalueRef ::bind ( & mut v ) , ) ) ) ) ) , ) ).as_ptr() as *mut i32 ) ) = 9
    };
    assert!((*(v).back()) == (9));
    object!(found,  std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  , |found| { temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());temporary!(__tmp_37: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());temporary!(__tmp_38: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());match ( temporary!(__tmp_36 = 2 ) as *const i32  ,) { (__tmp_35,) => { {let __it = (temporary!(__tmp_37 = vector_rbegin_11 ( LvalueRef ::bind ( & mut v ) , ) )).bind_parameter_object().as_ptr(); let __last = (temporary!(__tmp_38 = vector_rend_12 ( LvalueRef ::bind ( & mut v ) , ) )).bind_parameter_object().as_ptr(); while NotEqualComparable::is_not_equal(__it.bind_lvalue_const(), __last.bind_lvalue_const()) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.bind_lvalue_const()), ( &( * __tmp_35 )  ).bind_lvalue_const(), ) { PrefixIncrement::prefix_increment(__it.bind_lvalue()); } Constructor::construct( found , (__it.bind_rvalue(),));} } }  });
    {
        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        assert!( (   (   * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const found ) , ) ).as_ptr() as *mut i32 )   ) == ( 2 )   ) && (   (   * ((Indirection::indirection((temporary!(__tmp_39, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const found ) , &raw mut __tmp_39 , ) )).bind_lvalue_const())).as_ptr() as *mut i32 )   ) == ( 3 )   )  )
    };
    {
        temporary!(__tmp_40: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_41: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_40 = vector_rbegin_11(LvalueRef::bind(&mut v),)))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_41 = vector_rend_12(LvalueRef::bind(&mut v),)))
                .bind_parameter_object()
                .as_ptr();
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
    assert!(((*(v).front()) == (9)) && ((*(v).back()) == (1)));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"abc".as_ptr(),
        (0..)
            .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_43: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (*temporary!(__tmp_42, {
                let _first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rbegin_14 ( LvalueRef ::bind ( & mut s ) , ) ;
                let _last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = basic_string_rend_15 ( LvalueRef ::bind ( & mut s ) , ) ;
                temporary!(__tmp_43 = CxxAllocator::zero_init());
                basic_string_construct_16(
                    &raw mut __tmp_42,
                    _first,
                    _last,
                    LvalueRef::bind(&mut __tmp_43),
                )
            })) == {
                std::slice::from_raw_parts(
                    c"cba".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"cba".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }
        )
    };
    let mut constant: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"xyz".as_ptr(),
        (0..)
            .take_while(|&i| *(c"xyz".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_constant = DestroyGuard::new(&raw mut constant);
    {
        temporary!(__tmp_44: std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ = ZeroInitialization::zero_init());
        temporary!(__tmp_45: std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ = ZeroInitialization::zero_init());
        assert!( (   (   ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_44 = basic_string_rbegin_17 ( LvalueRef ::bind ( & constant ) , ) ) ) ) ) , ) ).as_ptr() as *const libc::c_char ) ) as i32   ) == (   ( 'z' as libc::c_char ) as i32   )   ) && (   (   ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(& ( * (temporary!(__tmp_45 = prev_18 ( basic_string_crend_19 ( LvalueRef ::bind ( & constant ) , ) , 1_isize , ) ) ) ) ) , ) ).as_ptr() as *const libc::c_char ) ) as i32   ) == (   ( 'x' as libc::c_char ) as i32   )   )  )
    };
    let mut numbers: [i32; 3] = [1, 2, 3];
    {
        temporary!(__tmp_46: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_47: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        assert!(
            ((*((std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(
                &(*(temporary!(__tmp_46 = rbegin_20(&mut numbers,))))
            ),))
            .as_ptr() as *mut i32))
                == (3))
                && (({
                    temporary!(__tmp_47 = rend_21(&mut numbers,));
                    temporary!(__tmp_48 = rbegin_20(&mut numbers,));
                    operator_sub_8(
                        LvalueRef::bind(&mut __tmp_47),
                        LvalueRef::bind(&mut __tmp_48),
                    )
                }) == (3_isize))
        )
    };
    let mut array: [i32; 3] = [4, 5, 6];
    {
        temporary!(__tmp_49: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_50: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init());
        assert!(
            ((*((std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(
                &(*(temporary!(__tmp_49 = array_rbegin_22(LvalueRef::bind(&mut array),))))
            ),))
            .as_ptr() as *mut i32))
                == (6))
                && ((*((std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(
                    &(*(temporary!(__tmp_50 = rbegin_23(LvalueRef::bind(&mut array),))))
                ),))
                .as_ptr() as *mut i32))
                    == (6))
        )
    };
    let mut reversed: std_reverse_iterator_int_ptr_ =
        make_reverse_iterator_10(numbers.as_mut_ptr().offset((2) as isize));
    assert!(
        (*((std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(&raw const reversed),))
            .as_ptr() as *mut i32))
            == (2)
    );
    return 0;
}
pub unsafe fn advance_by_24(
    it: LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it =  it.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
    std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_add_assign ( LvalueRef::bind(&raw mut ( * it ) ) ,   n as isize   , ) ;
}
pub unsafe fn advance_25(
    it: LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    mut n: i64,
) {
    let it =  it.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
    advance_by_24(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn prev_18(
    mut it : std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    mut n: isize,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    advance_25(LvalueRef::bind(&mut it), -n as i64);
    return it.clone();
}
pub unsafe fn rbegin_23(c: LvalueRef<[i32; 3]>) -> std_reverse_iterator_int_ptr_ {
    let c = c.as_ptr() as *mut [i32; 3];
    return array_rbegin_22(LvalueRef::bind(c));
}
pub unsafe fn rbegin_20(array: *mut [i32; 3]) -> std_reverse_iterator_int_ptr_ {
    return {
        let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_int_ptr_::constructor_2(
            &raw mut __v,
            (*array).as_mut_ptr().offset((3_u64) as isize),
        );
        __v
    };
}
pub unsafe fn rend_21(array: *mut [i32; 3]) -> std_reverse_iterator_int_ptr_ {
    return {
        let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_int_ptr_::constructor_2(
            &raw mut __v,
            (*array).as_mut_ptr().offset((0) as isize),
        );
        __v
    };
}
pub unsafe fn allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_27(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_28(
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
pub unsafe fn allocator_construct_29(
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
pub unsafe fn allocator_destroy_30(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn array_end_31(self_: LvalueRef<[i32; 3]>) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut [i32; 3];
    return (*self_).as_mut_ptr().offset((3_u64) as isize);
}
pub unsafe fn array_rbegin_22(self_: LvalueRef<[i32; 3]>) -> std_reverse_iterator_int_ptr_ {
    let self_ = self_.as_ptr() as *mut [i32; 3];
    return {
        let mut __v: std_reverse_iterator_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_int_ptr_::constructor_2(
            &raw mut __v,
            array_end_31(LvalueRef::bind(self_)),
        );
        __v
    };
}
pub unsafe fn basic_string_construct_16(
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
        operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let mut __tmp_51 = {
                    * ((std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut libc::c_char )
                };
                (string).pop();
                (string).push(__tmp_51);
                (string).push(0)
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_rbegin_14(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_52: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_52 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr().add((  * self_   ).len() - 1)) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rbegin_17(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    {
        temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_53 = RandomAccessIterator::Vec((  * self_   ).as_ptr().add((  * self_   ).len() - 1).cast_mut()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_rend_15(
    self_: LvalueRef<Vec<libc::c_char>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    {
        temporary!(__tmp_54: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_54 = RandomAccessIterator::Vec((  * self_   ).as_mut_ptr()) )) ) ;
            __v
        };
    };
}
pub unsafe fn basic_string_crend_19(
    self_: LvalueRef<Const<Vec<libc::c_char>>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr() as *const Vec<libc::c_char>;
    {
        temporary!(__tmp_55: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_55 = RandomAccessIterator::Vec((  * self_   ).as_ptr().cast_mut()) )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rbegin_11(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_56 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}pub unsafe fn vector_crbegin_13 ( self_: LvalueRef<Const<CxxVector<i32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
    let self_ = self_.as_ptr() as *const CxxVector<i32>;
    {
        temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_57 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_12(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_58 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
impl AdditionAssignment<isize , LvalueRef<Self >, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type AdditionAssignmentResult = LvalueRef<Self >; unsafe fn addition_assignment ( a: LvalueRef<Self >, b: LvalueRef<Const<isize >>, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; let b =  b.as_ptr() as *const isize  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_add_assign ( LvalueRef::bind(&raw mut ( * a ) ) ,   ( * b ) as isize   , ) ).as_ptr() as *mut Self ) ) ) } }
impl SubtractionAssignment<isize , LvalueRef<Self >, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionAssignmentResult = LvalueRef<Self >; unsafe fn subtraction_assignment ( a: LvalueRef<Self >, b: LvalueRef<Const<isize >>, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; let b =  b.as_ptr() as *const isize  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_sub_assign ( LvalueRef::bind(&raw mut ( * a ) ) ,   ( * b ) as isize   , ) ).as_ptr() as *mut Self ) ) ) } }
impl Addition<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type AdditionResult = Self ; unsafe fn addition ( __return: *mut Self , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const isize  ; __return .write ( Self :: operator_add ( LvalueRef::bind(&raw const ( * a ) ) ,   ( * b ) as isize   , ) ) ;
} }
impl Subtraction<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionResult = Self ; unsafe fn subtraction ( __return: *mut Self , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const isize  ; __return .write ( Self :: operator_sub ( LvalueRef::bind(&raw const ( * a ) ) ,   ( * b ) as isize   , ) ) ;
} }
impl Subtraction<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionResult = isize ; unsafe fn subtraction ( __return: *mut isize , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_sub_7 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Subscripting<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubscriptingResult = LvalueRef<i32 >; unsafe fn subscripting ( a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) -> LvalueRef<i32 > { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const isize  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_index ( LvalueRef::bind(&raw const ( * a ) ) ,   ( * b ) as isize   , ) ).as_ptr() as *mut i32 ) ) ) } }
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type IndirectionResult = LvalueRef<i32 >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<i32 > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut i32 ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl PrefixDecrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixDecrementResult = LvalueRef<Self >; unsafe fn prefix_decrement ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_dec_10 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixDecrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixDecrementResult = Self ; unsafe fn postfix_decrement ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_dec_11 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type Result = bool ; unsafe fn less ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_lt_3 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl GreaterThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type GreaterResult = bool ; unsafe fn greater ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_gt_4 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl LessEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type LessEqualResult = bool ; unsafe fn less_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_le_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl GreaterEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type GreaterEqualResult = bool ; unsafe fn greater_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ge_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<()> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn construct ( __return: *mut Self , __args: () ) { let () = __args; std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_1(__return) ;
} }
pub unsafe fn __cpp2rust_init_globals() {}
