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
    __empty: u8,
}
impl std_compare_three_way {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<libc::c_char>>,
        u_: LvalueRef<Vec<libc::c_char>>,
    ) -> libcc2rs::StrongOrdering {
        let this = (this.as_ptr() as *const std_compare_three_way);
        let t_ = (t_.as_ptr() as *mut Vec<libc::c_char>);
        let u_ = (u_.as_ptr() as *mut Vec<libc::c_char>);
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
        let this = (this.as_ptr() as *const std_compare_three_way);
        let t_ = (t_.as_ptr() as *mut i32);
        let u_ = (u_.as_ptr() as *mut i32);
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
impl std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container = (container.as_ptr() as *mut CxxVector<Vec<libc::c_char>> ); (&raw mut (*this).container_).write(( container ) ); } pub unsafe fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); let value = (value.as_ptr() as *const Vec<libc::c_char> ); CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_lvalue_const()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = (this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ); return LvalueRef ::bind ( & mut ( * this ) ) ;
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
        let container = (container.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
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
    let container = (container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
pub unsafe fn back_inserter_1(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = (container.as_ptr() as *mut CxxVector<i32>);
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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    base_: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let base = (base.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); Constructor::construct((&raw mut (*this).base_), ((base ).bind_lvalue_const(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); Constructor::construct((__return), ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); object!(position, (RandomAccessIterator<Vec<libc::c_char>> ), |position| Constructor::construct((position), ((& ( * this ) . base_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut position ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& mut position ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ ); SubtractionAssignment::subtraction_assignment((& mut ( * this ) . base_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = *mut Vec<libc::c_char> ; type Reference = LvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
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
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = (base.as_ptr() as *mut RandomAccessIterator<i32>);
        Constructor::construct((&raw mut (*this).base_), ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        Constructor::construct((__return), ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        object!(position, (RandomAccessIterator<i32>), |position| {
            Constructor::construct((position), ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut i32)),
        );
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = (this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        SubtractionAssignment::subtraction_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
    let b = (b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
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
    let a = (a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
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
    let a = (a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
    let b = (b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ );
    return {
        temporary!(__tmp_5: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>> ), (temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>> ),) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn operator_sub_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a = (a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    return {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ((temporary!(__tmp_9, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_9 , ) ) as *const RandomAccessIterator<i32> ), (temporary!(__tmp_11, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_11 , ) ) as *const RandomAccessIterator<i32> ),) { (__tmp_8, __tmp_10,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_8 ).bind_lvalue_const(), (__tmp_10 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_int_ {
    __empty: u8,
}
impl std_hash_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = (this.as_ptr() as *const std_hash_int_);
        return (value as usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_void_ {
    __empty: u8,
}
impl std_equal_to_void_ {
    pub unsafe fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        return (&(*a)) == (&(*b));
    }
    pub unsafe fn operator_call_1_const_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) == (*b));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_equal_to_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) == (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_void_ {
    __empty: u8,
}
impl std_less_void_ {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<libc::c_char>>,
        b: LvalueRef<Vec<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *mut Vec<libc::c_char>);
        let b = (b.as_ptr() as *mut Vec<libc::c_char>);
        return libcc2rs::is_lt((StrongOrdering::from((*a).compare_chars((*b).chars()))));
    }
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_
{
    __empty: u8,
}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_ { pub unsafe fn key ( value: LvalueRef<Const<(Vec<libc::c_char>, i64) >>, ) -> LvalueRef<Const<Vec<libc::c_char> >> { let value = (value.as_ptr() as *const (Vec<libc::c_char>, i64) ); return LvalueRef ::bind ( & (( * value ) ).0 ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_map_int__long_ {
    __empty: u8,
}
impl std___cpp2rust_key_of_map_int__long_ {
    pub unsafe fn key(value: LvalueRef<Const<(i32, i64)>>) -> LvalueRef<Const<i32>> {
        let value = (value.as_ptr() as *const (i32, i64));
        return LvalueRef::bind(&(*value).0);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub __node_ : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__
{
    pub __node_: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ ); (&raw mut (*this).__node_).write(( * other ) . __node_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ > { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ ); let other = (other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ ); let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = ( * other ) . __node_ ;
;
;
( * other ) . __node_ = std::ptr::null_mut() ;
{ let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . __node_ = node ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ ); { let __p = ( * this ) . __node_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { __node_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { pub position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ ); (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >::default() , } } } }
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<(Vec<libc::c_char>, i64) >, ) { let args = (args.as_ptr() as *mut (Vec<libc::c_char>, i64) ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); Constructor::construct((&raw mut (*this).value), ((args ).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_2_2(this: *mut Self, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<Vec<libc::c_char> >>, ) { let key = (key.as_ptr() as *const Vec<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_hash_link >::default() ); (&raw mut (*this).code).write(0_usize ); { (&raw mut (*&raw mut (*this).value).0).write((( * key ) ).clone() ) ;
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
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { unsafe fn upcast(__p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) -> *mut std___cpp2rust_hash_link  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link ) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__> for std___cpp2rust_hash_link { unsafe fn downcast(__p: *mut std___cpp2rust_hash_link ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  { (derived_ptr!(__p, std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) { let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this).code).write(( * _a0 ) . code ); Constructor::construct((&raw mut (*this).value), ((& mut ( * _a0 ) . value ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<(i32, i64)>) {
        let args = (args.as_ptr() as *mut (i32, i64));
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        Constructor::construct((&raw mut (*this).value), ((args).bind_lvalue_const(),));
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub unsafe fn constructor_2_2(
        this: *mut Self,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = (key.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_hash_link>::default());
        (&raw mut (*this).code).write(0_usize);
        {
            (&raw mut (*&raw mut (*this).value).0).write((*key));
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
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__long__ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__,
    ) -> *mut std___cpp2rust_hash_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_link)
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__long__> for std___cpp2rust_hash_link {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_hash_link,
    ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ {
        (derived_ptr!(
            __p,
            std___cpp2rust_hash_node_std_pair_const_int__long__,
            __base
        ) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__)
    }
}
pub unsafe fn __cpp2rust_next_bucket_count_6(mut n: usize) -> usize {
    if ((n) < (14_usize)) {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut small_7))[(n)] as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while ((count) > (0_usize)) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_8))
            [((first).wrapping_add(half))] as usize)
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
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut primes_8))[(first)] as usize)
    } else {
        ((n) | (1_usize))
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
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Vec<libc::c_char>, i64) > { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ ); return LvalueRef ::bind ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ ); ( * this ) . __link_ = ( * ( * this ) . __link_ ) . next ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ ); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ = ( * this ) ;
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
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_hash_link , ) { (&raw mut (*this).__link_).write(link ); } pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> *const (Vec<libc::c_char>, i64) { let this = (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ ); return ( ( & mut ( * (derived_ptr!(( * this ) . __link_ , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value as *mut (Vec<libc::c_char>, i64) ) ) .cast_const() ;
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
        let this = (this.as_ptr()
            as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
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
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_hash_iterator_std_pair_const_int__long___false_);
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ = (*this);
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
            (this.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_);
        return (&mut (*(derived_ptr!(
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
pub unsafe fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ );
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_);
    return (((*a).__link_) == ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: StringHash,
    equal_: std_equal_to_void_,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, ) { let hash = (hash.as_ptr() as *const StringHash ); let equal = (equal.as_ptr() as *const std_equal_to_void_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const Vec<libc::c_char>  = key ; let _code: usize  = StringHash::hash((&( * key ) )) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__find_72_class_std_basic_string_char_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_6 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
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
} ( { let _count: usize  = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_1_1(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char> ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_
{
    head_: *mut std___cpp2rust_hash_link,
    buckets_: *mut *mut std___cpp2rust_hash_link,
    bucket_count_: usize,
    size_: usize,
    max_load_factor_: f32,
    next_resize_: usize,
    hash_: std_hash_int_,
    equal_: std_equal_to_void_,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { pub unsafe fn constructor_1(this: *mut Self, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_void_ >>, ) { let hash = (hash.as_ptr() as *const std_hash_int_ ); let equal = (equal.as_ptr() as *const std_equal_to_void_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * hash ) ); (&raw mut (*this).equal_).write(( * equal ) ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , 1_usize , ) ;
( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this ) , buckets , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn constructor_4(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) { let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); (&raw mut (*this).head_).write((Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ); (&raw mut (*this).buckets_).write(std::ptr::null_mut() ); (&raw mut (*this).bucket_count_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).max_load_factor_).write(1_f32 ); (&raw mut (*this).next_resize_).write(0_usize ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) { let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); (&raw mut (*this).head_).write(( * other ) . head_ ); (&raw mut (*this).buckets_).write(( * other ) . buckets_ ); (&raw mut (*this).bucket_count_).write(( * other ) . bucket_count_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).max_load_factor_).write(( * other ) . max_load_factor_ ); (&raw mut (*this).next_resize_).write(( * other ) . next_resize_ ); (&raw mut (*this).hash_).write(( * other ) . hash_ ); (&raw mut (*this).equal_).write(( * other ) . equal_ ); ( * other ) . head_ = (Box::leak(Box::<std___cpp2rust_hash_link >::new(<std___cpp2rust_hash_link >::default() )) as *mut std___cpp2rust_hash_link ) ;
( * other ) . buckets_ = std::ptr::null_mut() ;
( * other ) . size_ = 0_usize ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} pub unsafe fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(&raw mut __v, std::ptr::null_mut() ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( { let _count: usize  = ( * this ) . bucket_count_ ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , _count , ) } ) ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); swap((& mut ( * this ) . head_ ).bind_lvalue(), (& mut ( * other ) . head_ ).bind_lvalue()) ;
swap((& mut ( * this ) . buckets_ ).bind_lvalue(), (& mut ( * other ) . buckets_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . bucket_count_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . max_load_factor_ ).bind_lvalue(), (& mut ( * other ) . max_load_factor_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . next_resize_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
swap((& mut ( * this ) . hash_ ).bind_lvalue(), (& mut ( * other ) . hash_ ).bind_lvalue()) ;
swap((& mut ( * this ) . equal_ ).bind_lvalue(), (& mut ( * other ) . equal_ ).bind_lvalue()) ;
} pub unsafe fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let key = (key.as_ptr() as *const i32 ); return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(&raw mut __v, (base_ptr!(( { let _key: *const i32  = key ; let _code: usize  = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . hash_ ) , ( * key ) , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__find_72_int ( LvalueRef::bind(this ) , LvalueRef ::bind ( _key ) , _code , ) } ) , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __key ( mut link : *const std___cpp2rust_hash_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( ((std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value ) , ) ).as_ptr() as *const i32 ) ) ;
} unsafe fn __bucket ( this: LvalueRef<Const<Self>> , mut link : *const std___cpp2rust_hash_link , ) -> usize { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); return ( ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *const std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
} unsafe fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let mut count : usize = __cpp2rust_next_bucket_count_6 ( n , ) ;
;
;
if ( ( n ) != ( 0_usize ) ) { ( * this ) . next_resize_ = ( ( ( ( ( count as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} return count ;
} unsafe fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); if ( ( ( ( * this ) . size_ ) . wrapping_add ( n ) ) <= ( ( * this ) . next_resize_ ) ) { ;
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
} ( { let _count: usize  = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this ) , count , ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__rehash ( LvalueRef::bind(this ) , _count , ) } ) ;
} else { ( * this ) . next_resize_ = ( ( ( ( ( ( * this ) . bucket_count_ as f64 ) ) * ( ( ( * this ) . max_load_factor_ as f64 ) ) ) ) as usize ) ;
} } unsafe fn __attach ( this: LvalueRef<Self> , mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__grow ( LvalueRef::bind(this ) , 1_usize , ) ;
( * node ) . code = code ;
( { let _bucket: usize  = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__link_first ( LvalueRef::bind(this ) , (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) , _bucket , ) } ) ;
} ( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_  = ZeroInitialization::zero_init(); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(&raw mut __v, (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ) ;
__v } ;
} unsafe fn __link_first ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_hash_link , mut bucket : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); if ! ( ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() ) { ( * link ) . next = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next = link ;
;
return ;
;
} ( * link ) . next = ( * ( * this ) . head_ ) . next ;
( * ( * this ) . head_ ) . next = link ;
if ! ( ( ( * link ) . next ).is_null() ) { ( * ( * this ) . buckets_ . offset ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( ( * link ) . next ) .cast_const() , ) ) as isize ) ) = link ;
} ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = ( * this ) . head_ ;
} unsafe fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
let mut previous : *mut std___cpp2rust_hash_link = std::ptr::null_mut() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , ( link ) .cast_const() , ) ;
;
;
{ std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__link_first ( LvalueRef::bind(this ) , link , bucket , ) ;
} previous = link ;
previous_bucket = bucket ;
link = next ;
} } unsafe fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); if ( ( ( count ) != ( ( * this ) . bucket_count_ ) ) ) || ( ( ( * this ) . buckets_ ).is_null() ) { { let __p = ( * this ) . buckets_ ;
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
} } } unsafe fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
( * this ) . size_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this ) , count , ) ;
} unsafe fn __destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let mut link : *mut std___cpp2rust_hash_link = ( * ( * this ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : *mut std___cpp2rust_hash_link = ( * link ) . next ;
;
;
{ let __p = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
link = next ;
} ( * ( * this ) . head_ ) . next = std::ptr::null_mut() ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this ) , ( * other ) . bucket_count_ , ) ;
let mut last : *mut std___cpp2rust_hash_link = ( * this ) . head_ ;
;
;
{ let mut link : *mut std___cpp2rust_hash_link = ( * ( * other ) . head_ ) . next ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_1(__p, LvalueRef::bind(& mut ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . value )) ;
__p } ;
;
;
( * node ) . code = ( * (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ) . code ;
( * last ) . next = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
let mut bucket : usize = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(( this ) .cast_const() ) , (base_ptr!(node , __base) as *const std___cpp2rust_hash_link ) , ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) = last ;
} last = (base_ptr!(node , __base) as *mut std___cpp2rust_hash_link ) ;
} link = ( * link ) . next ;
} } ( * this ) . size_ = ( * other ) . size_ ;
( * this ) . max_load_factor_ = ( * other ) . max_load_factor_ ;
( * this ) . next_resize_ = ( * other ) . next_resize_ ;
} unsafe fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> *mut std___cpp2rust_hash_node_std_pair_const_int__long__ { let this = (this.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let key = (key.as_ptr() as *const i32 ); let mut bucket : usize = ( code ) . wrapping_rem ( ( * this ) . bucket_count_ ) ;
;
;
if ( ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ).is_null() { return std::ptr::null_mut() ;
} let mut link : *mut std___cpp2rust_hash_link = ( * ( * ( * this ) . buckets_ . offset ( ( bucket ) as isize ) ) ) . next ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ( ( std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(this ) , ( link ) .cast_const() , ) ) == ( bucket ) ) ) { let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = (derived_ptr!(link , std___cpp2rust_hash_node_std_pair_const_int__long__, __base) as *mut std___cpp2rust_hash_node_std_pair_const_int__long__ ) ;
;
;
if ( ( ( ( * node ) . code ) == ( code ) ) ) && ( std_equal_to_void_ :: operator_call_1_const_int_ref_const_int_ref ( LvalueRef::bind(&raw const ( * this ) . equal_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind ( ((std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32 ) ) , ) ) { return node ;
} link = ( * link ) . next ;
} return std::ptr::null_mut() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . buckets_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut std___cpp2rust_hash_link >()))) } } ;
{ let __p = ( * this ) . head_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let other = (other.as_ptr() as *const std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); if ( ( ( this ) .cast_const() ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this ) , ) ;
( * this ) . hash_ = ( * other ) . hash_ ;
( * this ) . equal_ = ( * other ) . equal_ ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); let other = (other.as_ptr() as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ); if ( ( this ) != ( ( other ) ) ) { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::clear ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
( * other ) . next_resize_ = 0_usize ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , 1_usize , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
static mut small_7: std::cell::LazyCell<[u32; 14]> = std::cell::LazyCell::new(|| unsafe {
    [
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ]
});
static mut primes_8: std::cell::LazyCell<[u32; 239]> = std::cell::LazyCell::new(|| unsafe {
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
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { unsafe fn upcast(__p: *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ) -> *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ ) -> *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___  { (derived_ptr!(__p, std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___, __base) as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub unsafe fn operator_index_2 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> LvalueRef<i64 > { let this = (this.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ); let key = (key.as_ptr() as *const Vec<libc::c_char> ); let mut code : usize = StringHash::hash((&( * key ) )) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__find_72_class_std_basic_string_char_ ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { node = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } ;
std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_5(this: *mut Self, mut __a0: usize , __a1: LvalueRef<Const<StringHash >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, ) { let __a1 = (__a1.as_ptr() as *const StringHash ); let __a2 = (__a2.as_ptr() as *const std_equal_to_void_ ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_1(&raw mut (*this).__base, __a0 , LvalueRef::bind(__a1 ), LvalueRef::bind(__a2 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_> for std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { unsafe fn upcast(__p: *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ ) -> *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ) } }
impl Downcast<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___> for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { unsafe fn downcast(__p: *mut std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ ) -> *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___  { (derived_ptr!(__p, std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___, __base) as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ ) } }
impl std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { pub unsafe fn operator_index_2 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i64 > { let this = (this.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ ); let key = (key.as_ptr() as *const i32 ); let mut code : usize = std_hash_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . __base . hash_ ) , ( * key ) , ) ;
;
;
let mut node : *mut std___cpp2rust_hash_node_std_pair_const_int__long__ = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__find_72_int ( LvalueRef::bind(&raw const ( * this ) . __base ) , LvalueRef ::bind ( key ) , code , ) ;
;
;
if ( node ).is_null() { node = { let __p: *mut std___cpp2rust_hash_node_std_pair_const_int__long__  = Box::leak(Box::new(<std___cpp2rust_hash_node_std_pair_const_int__long__ >::zero_init())); std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_2_2(__p, <std___cpp2rust_mapped >::default() , LvalueRef::bind(key )) ;
__p } ;
std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__attach ( LvalueRef::bind(&raw mut ( * this ) . __base ) , node , code , ) ;
} return LvalueRef ::bind ( & mut (( * node ) . value ).1 ) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >>, ) { let _a0 = (_a0.as_ptr() as *const std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_4(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >, ) { let _a0 = (_a0.as_ptr() as *mut std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_5(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_5(this: *mut Self, mut __a0: usize , __a1: LvalueRef<Const<std_hash_int_ >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, ) { let __a1 = (__a1.as_ptr() as *const std_hash_int_ ); let __a2 = (__a2.as_ptr() as *const std_equal_to_void_ ); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_1(&raw mut (*this).__base, __a0 , LvalueRef::bind(__a1 ), LvalueRef::bind(__a2 )) ;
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
impl std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); Constructor::construct((&raw mut (*this).first_), ((first ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).last_), ((last ).bind_lvalue_const(),)) ;
(&raw mut (*this).pred_).write(pred ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ ); 'loop_: while true { 'for_body: { object!(it, (RandomAccessIterator<Vec<libc::c_char>> ), |it| Constructor::construct((it), ((first ).bind_lvalue_const(),)) ); ;
;
object!(pattern, (RandomAccessIterator<Vec<libc::c_char>> ), |pattern| Constructor::construct((pattern), ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((& mut pattern ).bind_lvalue_const(), (& ( * this ) . last_ ).bind_lvalue_const()) { __return .write ( (((( * first ) ).clone()), ((it ).clone())) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((& mut it ).bind_lvalue_const(), (last ).bind_lvalue_const()) { __return .write ( (((( * last ) ).clone()), ((( * last ) ).clone())) ) ;
return ;
;
} if ! ( ( { let _a: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; let _b: *mut Vec<libc::c_char>  = & mut ( * ((Indirection::indirection((& mut pattern ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ; std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) { break ;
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
impl std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).first_), ((first ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this).last_), ((last ).bind_lvalue_const(),)) ;
(&raw mut (*this).pred_).write(pred ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); let this = (this.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ ); 'loop_: while true { 'for_body: { object!(it, (RandomAccessIterator<i32> ), |it| Constructor::construct((it), ((first ).bind_lvalue_const(),)) ); ;
;
object!(pattern, (RandomAccessIterator<i32> ), |pattern| Constructor::construct((pattern), ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((& mut pattern ).bind_lvalue_const(), (& ( * this ) . last_ ).bind_lvalue_const()) { __return .write ( (((( * first ) ).clone()), ((it ).clone())) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((& mut it ).bind_lvalue_const(), (last ).bind_lvalue_const()) { __return .write ( (((( * last ) ).clone()), ((( * last ) ).clone())) ) ;
return ;
;
} if ! ( ( { let _a: *mut i32  = & mut ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; let _b: *mut i32  = & mut ( * ((Indirection::indirection((& mut pattern ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) ) { break ;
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
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut hash: StringHash , mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); Constructor::construct((&raw mut (*this).first_), ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write({let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_5(&raw mut (*this).shifts_, 0_usize , LvalueRef::bind(& hash ), LvalueRef::bind(& pred )) ;
(&raw mut (*this).pred_).write(pred ); { let mut i : isize = 0_isize ;
;
;
'loop_: while ( ( ( ( i ) + ( 1_isize ) ) ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * ((( { let _key: *const Vec<libc::c_char>  = & ( * Subscripting::subscripting((& mut ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ :: operator_index_2 ( LvalueRef::bind(&raw mut ( * this ) . shifts_ ) , LvalueRef ::bind ( _key ) , ) } ) ).as_ptr() as *mut i64 ) ) = ( ( ( ( ( ( * this ) . size_ ) - ( 1_isize ) ) ) - ( i ) ) as i64 ) ;
} i .prefix_inc() ;
} } } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); Constructor::construct((&raw mut (*this).first_), ((& ( * _a0 ) . first_ ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_3(&raw mut (*this).shifts_, LvalueRef::bind(& ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); Constructor::construct((&raw mut (*this).first_), ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_4(&raw mut (*this).shifts_, RvalueRef::bind(& mut ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); if ( ( ( * this ) . size_ ) == ( 0_isize ) ) { __return .write ( (((( * first ) ).clone()), ((( * first ) ).clone())) ) ;
return ;
;
} 'loop_: while ( ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ) >= ( ( * this ) . size_ ) ) { let mut i : isize = ( ( ( * this ) . size_ ) - ( 1_isize ) ) ;
;
;
'loop_: while ( { let _a: *mut Vec<libc::c_char>  = & mut ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; let _b: *mut Vec<libc::c_char>  = & mut ( * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { if ( ( i ) == ( 0_isize ) ) { __return .write ( (((( * first ) ).clone()), ({ let mut __v: RandomAccessIterator<Vec<libc::c_char>>  = ZeroInitialization::zero_init(); Addition::addition((&raw mut __v), (first ).bind_lvalue_const(), (&(( * this ) . size_ )).bind_lvalue_const()) ;
__v } )) ) ;
return ;
;
} i .prefix_dec() ;
} let mut shift : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ = ( { let _key: *const Vec<libc::c_char>  = & ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(( ( ( * this ) . size_ ) - ( 1_isize ) ) )).bind_lvalue_const()).as_ptr() ) ; std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::find_42 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , LvalueRef ::bind ( _key ) , ) } ) ;
;
;
AdditionAssignment::addition_assignment((first ).bind_lvalue(), (&(( if { temporary!(__tmp_12: std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_  = & shift ; temporary!(__tmp_12 = std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::end_14 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , ) ); operator_eq_9 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_12 ) , ) } ) } { ( ( * this ) . size_ as i64 ) } else { (( * std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ :: operator_arrow ( LvalueRef::bind(&raw const shift ) , ) ) ).1 } as isize ) )).bind_lvalue_const()).as_ptr() ;
} __return .write ( (((( * last ) ).clone()), ((( * last ) ).clone())) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { first_ : RandomAccessIterator<i32> , size_ : isize , shifts_ : std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ , pred_ : std_equal_to_void_ , }
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut hash: std_hash_int_ , mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); Constructor::construct((&raw mut (*this).first_), ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write({let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_5(&raw mut (*this).shifts_, 0_usize , LvalueRef::bind(& hash ), LvalueRef::bind(& pred )) ;
(&raw mut (*this).pred_).write(pred ); { let mut i : isize = 0_isize ;
;
;
'loop_: while ( ( ( ( i ) + ( 1_isize ) ) ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * ((( { let _key: *const i32  = & ( * Subscripting::subscripting((& mut ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ :: operator_index_2 ( LvalueRef::bind(&raw mut ( * this ) . shifts_ ) , LvalueRef ::bind ( _key ) , ) } ) ).as_ptr() as *mut i64 ) ) = ( ( ( ( ( ( * this ) . size_ ) - ( 1_isize ) ) ) - ( i ) ) as i64 ) ;
} i .prefix_inc() ;
} } } pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); Constructor::construct((&raw mut (*this).first_), ((& ( * _a0 ) . first_ ).bind_lvalue_const(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_3(&raw mut (*this).shifts_, LvalueRef::bind(& ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); Constructor::construct((&raw mut (*this).first_), ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).size_).write(( * _a0 ) . size_ ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_4(&raw mut (*this).shifts_, RvalueRef::bind(& mut ( * _a0 ) . shifts_ )) ;
(&raw mut (*this).pred_).write(( * _a0 ) . pred_ ); } pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); let this = (this.as_ptr() as *const std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); if ( ( ( * this ) . size_ ) == ( 0_isize ) ) { __return .write ( (((( * first ) ).clone()), ((( * first ) ).clone())) ) ;
return ;
;
} 'loop_: while ( ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (last ).bind_lvalue_const(), (first ).bind_lvalue_const()); __r} ) >= ( ( * this ) . size_ ) ) { let mut i : isize = ( ( ( * this ) . size_ ) - ( 1_isize ) ) ;
;
;
'loop_: while ( { let _a: *mut i32  = & mut ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; let _b: *mut i32  = & mut ( * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(i )).bind_lvalue_const()).as_ptr() ) ; std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(&raw const ( * this ) . pred_ ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) } ) { if ( ( i ) == ( 0_isize ) ) { __return .write ( (((( * first ) ).clone()), ({ let mut __v: RandomAccessIterator<i32>  = ZeroInitialization::zero_init(); Addition::addition((&raw mut __v), (first ).bind_lvalue_const(), (&(( * this ) . size_ )).bind_lvalue_const()) ;
__v } )) ) ;
return ;
;
} i .prefix_dec() ;
} let mut shift : std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ = ( { let _key: *const i32  = & ( * Subscripting::subscripting((first ).bind_lvalue_const(), (&(( ( ( * this ) . size_ ) - ( 1_isize ) ) )).bind_lvalue_const()).as_ptr() ) ; std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::find_42 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , LvalueRef ::bind ( _key ) , ) } ) ;
;
;
AdditionAssignment::addition_assignment((first ).bind_lvalue(), (&(( if { temporary!(__tmp_13: std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ = ZeroInitialization::zero_init());( { let _a: *const std___cpp2rust_hash_iterator_std_pair_const_int__long___true_  = & shift ; temporary!(__tmp_13 = std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::end_14 ( LvalueRef::bind(&raw const ( * this ) . shifts_ . __base ) , ) ); operator_eq_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_13 ) , ) } ) } { ( ( * this ) . size_ as i64 ) } else { (( * std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ :: operator_arrow ( LvalueRef::bind(&raw const shift ) , ) ) ).1 } as isize ) )).bind_lvalue_const()).as_ptr() ;
} __return .write ( (((( * last ) ).clone()), ((( * last ) ).clone())) ) ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, mut hash: StringHash , mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); { temporary!(__tmp_14: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_15: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(&raw mut (*this).searcher_, ParameterObject::bind(temporary!(__tmp_14, Constructor::construct((&raw mut __tmp_14), ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct((&raw mut __tmp_15), ((last ).bind_lvalue_const(),)) )) , hash , pred ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_3(&raw mut (*this).searcher_, LvalueRef::bind(& ( * _a0 ) . searcher_ )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_4(&raw mut (*this).searcher_, RvalueRef::bind(& mut ( * _a0 ) . searcher_ )) ;
} pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) , first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>> ); let this = (this.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ ); { temporary!(__tmp_16: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());temporary!(__tmp_17: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());( { temporary!(__tmp_16, Constructor::construct((&raw mut __tmp_16), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_17, Constructor::construct((&raw mut __tmp_17), ((last ).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * this ) . searcher_ ) , __return , ParameterObject::bind(& mut __tmp_16) , ParameterObject::bind(& mut __tmp_17) , ) } ) } ;
return ;
;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut hash: std_hash_int_ , mut pred: std_equal_to_void_ , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); { temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(&raw mut (*this).searcher_, ParameterObject::bind(temporary!(__tmp_18, Constructor::construct((&raw mut __tmp_18), ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_19, Constructor::construct((&raw mut __tmp_19), ((last ).bind_lvalue_const(),)) )) , hash , pred ) } ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 = (_a0.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_3(&raw mut (*this).searcher_, LvalueRef::bind(& ( * _a0 ) . searcher_ )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_4(&raw mut (*this).searcher_, RvalueRef::bind(& mut ( * _a0 ) . searcher_ )) ;
} pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>) , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let last = (last.as_ptr() as *mut RandomAccessIterator<i32> ); let this = (this.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ ); { temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_20, Constructor::construct((&raw mut __tmp_20), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_21, Constructor::construct((&raw mut __tmp_21), ((last ).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * this ) . searcher_ ) , __return , ParameterObject::bind(& mut __tmp_20) , ParameterObject::bind(& mut __tmp_21) , ) } ) } ;
return ;
;
} }
pub unsafe fn P_11(x: LvalueRef<Const<bool>>) {
    let x = (x.as_ptr() as *const bool);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*x));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn P_12(x: LvalueRef<Const<i64>>) {
    let x = (x.as_ptr() as *const i64);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*x));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn P_13(x: LvalueRef<Const<Vec<libc::c_char>>>) {
    let x = (x.as_ptr() as *const Vec<libc::c_char>);
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn P_14(x: LvalueRef<Const<i32>>) {
    let x = (x.as_ptr() as *const i32);
    {
        {
            (*libcc2rs::cout_unsafe()).put((*x));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
}
pub unsafe fn show_15(c: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>) {
    let c = (c.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    {
        (*libcc2rs::cout_unsafe()).put(('[' as libc::c_char));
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
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn show_16(c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = (c.as_ptr() as *const CxxVector<i32>);
    {
        (*libcc2rs::cout_unsafe()).put(('[' as libc::c_char));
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
                    (*libcc2rs::cout_unsafe()).put((*x));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn run_17(
    values: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
    last: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let values = (values.as_ptr() as *const CxxVector<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *const Vec<libc::c_char>);
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_22: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_25: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<Vec<libc::c_char>> =
                    ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_22 = (v).begin());
                    temporary!(__tmp_23 = (v).end());
                    temporary!(__tmp_24 = (o).begin());
                    temporary!(
                        __tmp_25,
                        Addition::addition(
                            (&raw mut __tmp_25),
                            (&mut ((o).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    );
                    partial_sort_copy_18(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_22),
                        ParameterObject::bind(&mut __tmp_23),
                        ParameterObject::bind(&mut __tmp_24),
                        ParameterObject::bind(&mut __tmp_25),
                    )
                });
            }
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_27: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_28: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_26: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_26 = ({
                        temporary!(__tmp_27 = (v).begin());
                        temporary!(__tmp_28 = (v).end());
                        is_heap_19(
                            ParameterObject::bind(&mut __tmp_27),
                            ParameterObject::bind(&mut __tmp_28),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_26))
            })
        };
        {
            temporary!(__tmp_32: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_33: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_31: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_35: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_29: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_29 = ((match (
                        (temporary!(
                            __tmp_31,
                            ({
                                temporary!(__tmp_32 = (v).begin());
                                temporary!(__tmp_33 = (v).end());
                                is_heap_until_20(
                                    &raw mut __tmp_31,
                                    ParameterObject::bind(&mut __tmp_32),
                                    ParameterObject::bind(&mut __tmp_33),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_35 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_30, __tmp_34) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_30).bind_lvalue_const(),
                                    (__tmp_34).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_29))
            })
        };
        {
            temporary!(__tmp_37: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_38: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_36 = ({
                        temporary!(__tmp_37 = (v).begin());
                        temporary!(__tmp_38 = (v).end());
                        is_sorted_21(
                            ParameterObject::bind(&mut __tmp_37),
                            ParameterObject::bind(&mut __tmp_38),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_36))
            })
        };
        {
            temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_43: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_41: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_39: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_39 = ((match (
                        (temporary!(
                            __tmp_41,
                            ({
                                temporary!(__tmp_42 = (v).begin());
                                temporary!(__tmp_43 = (v).end());
                                is_sorted_until_22(
                                    &raw mut __tmp_41,
                                    ParameterObject::bind(&mut __tmp_42),
                                    ParameterObject::bind(&mut __tmp_43),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_45 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_40, __tmp_44) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_40).bind_lvalue_const(),
                                    (__tmp_44).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_39))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_48: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_49: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_47: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_50: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_46,
                    Constructor::construct(
                        (&raw mut __tmp_46),
                        ((temporary!(__tmp_47, {
                            let __it = (temporary!(__tmp_48 = (v).begin()))
                                .bind_parameter_object()
                                .as_ptr();
                            let __last = (temporary!(__tmp_49 = (v).end()))
                                .bind_parameter_object()
                                .as_ptr();
                            if Cpp17EqualityComparable::is_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                Constructor::construct(
                                    (&raw mut __tmp_47),
                                    (__last.bind_rvalue(),),
                                );
                            } else {
                                Constructor::construct(
                                    (&raw mut __tmp_47),
                                    (__it.bind_lvalue_const(),),
                                );
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            (&raw mut __tmp_47).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __tmp_47).bind_lvalue(),
                                        );
                                        <Vec<libc::c_char> as AssignableFrom<_>>::assign_from(
                                            Indirection::indirection(
                                                (&raw mut __tmp_47).bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(__it.bind_lvalue_const()),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                PrefixIncrement::prefix_increment(
                                    (&raw mut __tmp_47).bind_lvalue(),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_50,
                    Constructor::construct(
                        (&raw mut __tmp_50),
                        ((&mut ((v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_51: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_51 = (v).begin());
                temporary!(__tmp_52 = (v).end());
                unique_copy_23(
                    ParameterObject::bind(&mut __tmp_51),
                    ParameterObject::bind(&mut __tmp_52),
                    back_inserter_0(LvalueRef::bind(&mut o)),
                )
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_56: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_57: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_55: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_59: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_53: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_53 = ((match (
                        (temporary!(
                            __tmp_55,
                            ({
                                temporary!(__tmp_56 = (v).begin());
                                temporary!(__tmp_57 = (v).end());
                                adjacent_find_24(
                                    &raw mut __tmp_55,
                                    ParameterObject::bind(&mut __tmp_56),
                                    ParameterObject::bind(&mut __tmp_57),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_59 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_54, __tmp_58) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_54).bind_lvalue_const(),
                                    (__tmp_58).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_53))
            })
        };
        {
            temporary!(__tmp_63: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_64: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_62: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_66: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_60: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_60 = ((match (
                        (temporary!(
                            __tmp_62,
                            ({
                                temporary!(__tmp_63 = (v).begin());
                                temporary!(__tmp_64 = (v).end());
                                adjacent_find_25(
                                    &raw mut __tmp_62,
                                    ParameterObject::bind(&mut __tmp_63),
                                    ParameterObject::bind(&mut __tmp_64),
                                    <std_less_void_>::default(),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_66 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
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
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_60))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_70: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_71: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_72: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_73: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_69: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_75: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_67: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_67 = ((match (
                        (temporary!(
                            __tmp_69,
                            ({
                                temporary!(__tmp_70 = (v).begin());
                                temporary!(__tmp_71 = (v).end());
                                temporary!(
                                    __tmp_72,
                                    Addition::addition(
                                        (&raw mut __tmp_72),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_73,
                                    Addition::addition(
                                        (&raw mut __tmp_73),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                search_26(
                                    &raw mut __tmp_69,
                                    ParameterObject::bind(&mut __tmp_70),
                                    ParameterObject::bind(&mut __tmp_71),
                                    ParameterObject::bind(&mut __tmp_72),
                                    ParameterObject::bind(&mut __tmp_73),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_75 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_68, __tmp_74) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_68).bind_lvalue_const(),
                                    (__tmp_74).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_67))
            })
        };
        {
            temporary!(__tmp_79: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_80: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_81: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_82: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_78: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_84: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_76: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_76 = ((match (
                        (temporary!(
                            __tmp_78,
                            ({
                                temporary!(__tmp_79 = (v).begin());
                                temporary!(__tmp_80 = (v).end());
                                temporary!(
                                    __tmp_81,
                                    Addition::addition(
                                        (&raw mut __tmp_81),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_82,
                                    Addition::addition(
                                        (&raw mut __tmp_82),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                find_end_27(
                                    &raw mut __tmp_78,
                                    ParameterObject::bind(&mut __tmp_79),
                                    ParameterObject::bind(&mut __tmp_80),
                                    ParameterObject::bind(&mut __tmp_81),
                                    ParameterObject::bind(&mut __tmp_82),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_84 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_77, __tmp_83) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_77).bind_lvalue_const(),
                                    (__tmp_83).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_76))
            })
        };
        {
            temporary!(__tmp_88: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_89: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_87: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_85: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_85 = ((match (
                        (temporary!(
                            __tmp_87,
                            ({
                                temporary!(__tmp_88 = (v).begin());
                                temporary!(__tmp_89 = (v).end());
                                let _value: *const Vec<libc::c_char> = &(*(v).element((1_usize)));
                                search_n_28(
                                    &raw mut __tmp_87,
                                    ParameterObject::bind(&mut __tmp_88),
                                    ParameterObject::bind(&mut __tmp_89),
                                    2,
                                    LvalueRef::bind(_value),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_91 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_86, __tmp_90) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_86).bind_lvalue_const(),
                                    (__tmp_90).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_85))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_95: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_96: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_98: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_99: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_97: std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_94: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_101: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_92: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_92 = ((match (
                        (temporary!(
                            __tmp_94,
                            ({
                                temporary!(__tmp_95 = (v).begin());
                                temporary!(__tmp_96 = (v).end());
                                temporary!(__tmp_97, std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(&raw mut __tmp_97, ParameterObject::bind(temporary!(__tmp_98, Addition::addition((&raw mut __tmp_98), (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_99, Addition::addition((&raw mut __tmp_99), (& mut ((v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , StringHash , <std_equal_to_void_ >::default() ) );
                                search_29(
                                    &raw mut __tmp_94,
                                    ParameterObject::bind(&mut __tmp_95),
                                    ParameterObject::bind(&mut __tmp_96),
                                    LvalueRef::bind(&mut __tmp_97),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_101 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_93, __tmp_100) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_93).bind_lvalue_const(),
                                    (__tmp_100).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_92))
            })
        };
        {
            temporary!(__tmp_105: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_106: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_108: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_109: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_107: std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_104: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_111: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_102: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_102 = ((match (
                        (temporary!(
                            __tmp_104,
                            ({
                                temporary!(__tmp_105 = (v).begin());
                                temporary!(__tmp_106 = (v).end());
                                temporary!(__tmp_107, std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__::constructor_1(&raw mut __tmp_107, ParameterObject::bind(temporary!(__tmp_108, Addition::addition((&raw mut __tmp_108), (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_109, Addition::addition((&raw mut __tmp_109), (& mut ((v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_equal_to_void_ >::default() ) );
                                search_30(
                                    &raw mut __tmp_104,
                                    ParameterObject::bind(&mut __tmp_105),
                                    ParameterObject::bind(&mut __tmp_106),
                                    LvalueRef::bind(&mut __tmp_107),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_111 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_103, __tmp_110) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_103).bind_lvalue_const(),
                                    (__tmp_110).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_102))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_115: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_116: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_117: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_118: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_114: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_120: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_112: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_112 = ((match (
                        (temporary!(
                            __tmp_114,
                            ({
                                temporary!(__tmp_115 = (v).begin());
                                temporary!(__tmp_116 = (v).end());
                                temporary!(
                                    __tmp_117,
                                    Addition::addition(
                                        (&raw mut __tmp_117),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_118,
                                    Addition::addition(
                                        (&raw mut __tmp_118),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                find_first_of_31(
                                    &raw mut __tmp_114,
                                    ParameterObject::bind(&mut __tmp_115),
                                    ParameterObject::bind(&mut __tmp_116),
                                    ParameterObject::bind(&mut __tmp_117),
                                    ParameterObject::bind(&mut __tmp_118),
                                )
                            })
                        )
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                        (temporary!(__tmp_120 = (v).begin())
                            as *const RandomAccessIterator<Vec<libc::c_char>>),
                    ) {
                        (__tmp_113, __tmp_119) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_113).bind_lvalue_const(),
                                    (__tmp_119).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_112))
            })
        };
        {
            temporary!(__tmp_122: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_123: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_121: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_121 = ({
                        temporary!(__tmp_122 = (v).begin());
                        temporary!(__tmp_123 = (v).end());
                        let _first2: std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = vector_rbegin_32 ( LvalueRef ::bind ( & mut v ) , ) ;
                        is_permutation_33(
                            ParameterObject::bind(&mut __tmp_122),
                            ParameterObject::bind(&mut __tmp_123),
                            _first2,
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_121))
            })
        };
        {
            temporary!(__tmp_125: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_126: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_127: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_128: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_124: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_124 = ({
                        temporary!(__tmp_125 = (v).begin());
                        temporary!(__tmp_126 = (v).end());
                        temporary!(__tmp_127 = (o).begin());
                        temporary!(__tmp_128 = (o).end());
                        is_permutation_34(
                            ParameterObject::bind(&mut __tmp_125),
                            ParameterObject::bind(&mut __tmp_126),
                            ParameterObject::bind(&mut __tmp_127),
                            ParameterObject::bind(&mut __tmp_128),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_124))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_130: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_131: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_129: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            P_13(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_129, {
                        let __it = (temporary!(__tmp_130 = (v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_131 = (v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_129), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_129).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_129).bind_lvalue(),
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
            temporary!(__tmp_133: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_134: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_132: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            P_13(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(
                        __tmp_132,
                        ({
                            temporary!(__tmp_133 = (v).begin());
                            temporary!(__tmp_134 = (v).end());
                            min_element_35(
                                &raw mut __tmp_132,
                                ParameterObject::bind(&mut __tmp_133),
                                ParameterObject::bind(&mut __tmp_134),
                            )
                        })
                    ))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut Vec<libc::c_char>)),
            ))
        };
        object!(
            p,
            (
                (
                    RandomAccessIterator<Vec<libc::c_char>>,
                    RandomAccessIterator<Vec<libc::c_char>>
                )
            ),
            |p| {
                temporary!(__tmp_135: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_136: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_135 = (v).begin());
                    temporary!(__tmp_136 = (v).end());
                    minmax_element_36(
                        p,
                        ParameterObject::bind(&mut __tmp_135),
                        ParameterObject::bind(&mut __tmp_136),
                    )
                })
            }
        );
        P_13(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).0).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)),
        ));
        P_13(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).1).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)),
        ));
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        {
            temporary!(__tmp_138: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_139: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_140: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_141: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_137: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_137 = ({
                        temporary!(__tmp_138 = (v).begin());
                        temporary!(__tmp_139 = (v).end());
                        temporary!(__tmp_140 = (o).begin());
                        temporary!(__tmp_141 = (o).end());
                        lexicographical_compare_37(
                            ParameterObject::bind(&mut __tmp_138),
                            ParameterObject::bind(&mut __tmp_139),
                            ParameterObject::bind(&mut __tmp_140),
                            ParameterObject::bind(&mut __tmp_141),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_137))
            })
        };
        {
            temporary!(__tmp_143: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_144: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_145: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_146: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_142: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_142 = (libcc2rs::is_lt(
                        ({
                            temporary!(__tmp_143 = (v).begin());
                            temporary!(__tmp_144 = (v).end());
                            temporary!(__tmp_145 = (o).begin());
                            temporary!(__tmp_146 = (o).end());
                            lexicographical_compare_three_way_38(
                                ParameterObject::bind(&mut __tmp_143),
                                ParameterObject::bind(&mut __tmp_144),
                                ParameterObject::bind(&mut __tmp_145),
                                ParameterObject::bind(&mut __tmp_146),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(&mut __tmp_142))
            })
        };
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<Vec<libc::c_char>>), |v| {
            Constructor::construct((v), ((values).bind_lvalue_const(),))
        });
        object!(o, (CxxVector<Vec<libc::c_char>>), |o| {
            Constructor::construct((o), (((v).size()),))
        });
        object!(w, (CxxVector<Vec<libc::c_char>>), |w| {
            Constructor::construct((w), ())
        });
        P_13(LvalueRef::bind({
            let __a: *const _ = (&mut *(v).element((0_usize)));
            let __b: *const _ = (&mut *(v).element((1_usize)));
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }));
        {
            temporary!(__tmp_149: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_148: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_147,
                    ({
                        temporary!(
                            __tmp_148 = CxxInitializerList::new(
                                (temporary!(
                                    __tmp_149 = [
                                        (*(v).element((0_usize))).clone(),
                                        (*(v).element((1_usize))).clone(),
                                        (*(v).element((2_usize))).clone(),
                                    ]
                                ) as *const Vec<libc::c_char>),
                                3
                            )
                        );
                        min_39(&raw mut __tmp_147, ParameterObject::bind(&mut __tmp_148))
                    })
                );
                P_13(LvalueRef::bind(&mut __tmp_147))
            })
        };
        P_13(LvalueRef::bind(
            (({
                let _value: *const Vec<libc::c_char> = &(*(v).element((0_usize)));
                let _low: *const Vec<libc::c_char> = &(*(v).element((1_usize)));
                let _high: *const Vec<libc::c_char> = if libcc2rs::is_lt(
                    (StrongOrdering::from(
                        (*(v).element((2_usize))).compare_chars((*(v).element((1_usize))).chars()),
                    )),
                ) {
                    (&mut (*(v).element((1_usize))) as *mut Vec<libc::c_char>)
                } else {
                    (&mut (*(v).element((2_usize))) as *mut Vec<libc::c_char>)
                };
                clamp_40(
                    LvalueRef::bind(_value),
                    LvalueRef::bind(_low),
                    LvalueRef::bind(_high),
                )
            })
            .as_ptr() as *const Vec<libc::c_char>),
        ));
        object!(
            m,
            (
                (
                    LvalueRef<Const<Vec<libc::c_char>>>,
                    LvalueRef<Const<Vec<libc::c_char>>>
                )
            ),
            |m| ({
                let _a: *const Vec<libc::c_char> = &(*(v).element((0_usize)));
                let _b: *const Vec<libc::c_char> = &(*(v).element((1_usize)));
                minmax_41(m, LvalueRef::bind(_a), LvalueRef::bind(_b))
            })
        );
        P_13(LvalueRef::bind(
            ((m).0.as_ptr() as *const Vec<libc::c_char>),
        ));
        object!(l, ((Vec<libc::c_char>, Vec<libc::c_char>)), |l| {
            temporary!(__tmp_151: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_150: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_150 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_151 = [
                                (*(v).element((0_usize))).clone(),
                                (*(v).element((1_usize))).clone(),
                                (*(v).element((2_usize))).clone(),
                            ]
                        ) as *const Vec<libc::c_char>),
                        3
                    )
                );
                minmax_42(l, ParameterObject::bind(&mut __tmp_150))
            })
        });
        P_13(LvalueRef::bind(&(l).1));
        show_15(LvalueRef::bind(&v));
        show_15(LvalueRef::bind(&o));
        show_15(LvalueRef::bind(&w));
    }
}
pub unsafe fn run_43(values: LvalueRef<Const<CxxVector<i32>>>, last: LvalueRef<Const<i32>>) {
    let values = (values.as_ptr() as *const CxxVector<i32>);
    let last = (last.as_ptr() as *const i32);
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_152: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_153: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_154: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_155: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(__tmp_152 = (v).begin());
                    temporary!(__tmp_153 = (v).end());
                    temporary!(__tmp_154 = (o).begin());
                    temporary!(
                        __tmp_155,
                        Addition::addition(
                            (&raw mut __tmp_155),
                            (&mut ((o).begin())).bind_lvalue_const(),
                            (&(3_isize)).bind_lvalue_const()
                        )
                    );
                    partial_sort_copy_44(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_152),
                        ParameterObject::bind(&mut __tmp_153),
                        ParameterObject::bind(&mut __tmp_154),
                        ParameterObject::bind(&mut __tmp_155),
                    )
                });
            }
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_157: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_158: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_156: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_156 = ({
                        temporary!(__tmp_157 = (v).begin());
                        temporary!(__tmp_158 = (v).end());
                        is_heap_45(
                            ParameterObject::bind(&mut __tmp_157),
                            ParameterObject::bind(&mut __tmp_158),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_156))
            })
        };
        {
            temporary!(__tmp_162: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_163: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_161: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_165: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_159: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_159 = ((match (
                        (temporary!(
                            __tmp_161,
                            ({
                                temporary!(__tmp_162 = (v).begin());
                                temporary!(__tmp_163 = (v).end());
                                is_heap_until_46(
                                    &raw mut __tmp_161,
                                    ParameterObject::bind(&mut __tmp_162),
                                    ParameterObject::bind(&mut __tmp_163),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_165 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_160, __tmp_164) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_160).bind_lvalue_const(),
                                    (__tmp_164).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_159))
            })
        };
        {
            temporary!(__tmp_167: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_168: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_166: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_166 = ({
                        temporary!(__tmp_167 = (v).begin());
                        temporary!(__tmp_168 = (v).end());
                        is_sorted_47(
                            ParameterObject::bind(&mut __tmp_167),
                            ParameterObject::bind(&mut __tmp_168),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_166))
            })
        };
        {
            temporary!(__tmp_172: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_173: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_171: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_175: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_169: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_169 = ((match (
                        (temporary!(
                            __tmp_171,
                            ({
                                temporary!(__tmp_172 = (v).begin());
                                temporary!(__tmp_173 = (v).end());
                                is_sorted_until_48(
                                    &raw mut __tmp_171,
                                    ParameterObject::bind(&mut __tmp_172),
                                    ParameterObject::bind(&mut __tmp_173),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_175 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_170, __tmp_174) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_170).bind_lvalue_const(),
                                    (__tmp_174).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_169))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_178: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_179: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_177: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_176: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_180: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            CxxVector::erase_range(
                (&mut v).bind_lvalue(),
                (temporary!(
                    __tmp_176,
                    Constructor::construct(
                        (&raw mut __tmp_176),
                        ((temporary!(__tmp_177, {
                            let __it = (temporary!(__tmp_178 = (v).begin()))
                                .bind_parameter_object()
                                .as_ptr();
                            let __last = (temporary!(__tmp_179 = (v).end()))
                                .bind_parameter_object()
                                .as_ptr();
                            if Cpp17EqualityComparable::is_equal(
                                __it.bind_lvalue_const(),
                                __last.bind_lvalue_const(),
                            ) {
                                Constructor::construct(
                                    (&raw mut __tmp_177),
                                    (__last.bind_rvalue(),),
                                );
                            } else {
                                Constructor::construct(
                                    (&raw mut __tmp_177),
                                    (__it.bind_lvalue_const(),),
                                );
                                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.bind_lvalue_const(),
                                    __last.bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            (&raw mut __tmp_177).bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            (&raw mut __tmp_177).bind_lvalue(),
                                        );
                                        <i32 as AssignableFrom<_>>::assign_from(
                                            Indirection::indirection(
                                                (&raw mut __tmp_177).bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(__it.bind_lvalue_const()),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                }
                                PrefixIncrement::prefix_increment(
                                    (&raw mut __tmp_177).bind_lvalue(),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_180,
                    Constructor::construct(
                        (&raw mut __tmp_180),
                        ((&mut ((v).end())).bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
            )
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_181: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_182: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_181 = (v).begin());
                temporary!(__tmp_182 = (v).end());
                unique_copy_49(
                    ParameterObject::bind(&mut __tmp_181),
                    ParameterObject::bind(&mut __tmp_182),
                    back_inserter_1(LvalueRef::bind(&mut o)),
                )
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_186: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_187: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_185: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_189: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_183: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_183 = ((match (
                        (temporary!(
                            __tmp_185,
                            ({
                                temporary!(__tmp_186 = (v).begin());
                                temporary!(__tmp_187 = (v).end());
                                adjacent_find_50(
                                    &raw mut __tmp_185,
                                    ParameterObject::bind(&mut __tmp_186),
                                    ParameterObject::bind(&mut __tmp_187),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_189 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_184, __tmp_188) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_184).bind_lvalue_const(),
                                    (__tmp_188).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_183))
            })
        };
        {
            temporary!(__tmp_193: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_194: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_192: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_196: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_190: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_190 = ((match (
                        (temporary!(
                            __tmp_192,
                            ({
                                temporary!(__tmp_193 = (v).begin());
                                temporary!(__tmp_194 = (v).end());
                                adjacent_find_51(
                                    &raw mut __tmp_192,
                                    ParameterObject::bind(&mut __tmp_193),
                                    ParameterObject::bind(&mut __tmp_194),
                                    <std_less_void_>::default(),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_196 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_191, __tmp_195) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_191).bind_lvalue_const(),
                                    (__tmp_195).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_190))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_200: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_201: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_202: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_203: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_199: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_205: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_197: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_197 = ((match (
                        (temporary!(
                            __tmp_199,
                            ({
                                temporary!(__tmp_200 = (v).begin());
                                temporary!(__tmp_201 = (v).end());
                                temporary!(
                                    __tmp_202,
                                    Addition::addition(
                                        (&raw mut __tmp_202),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_203,
                                    Addition::addition(
                                        (&raw mut __tmp_203),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                search_52(
                                    &raw mut __tmp_199,
                                    ParameterObject::bind(&mut __tmp_200),
                                    ParameterObject::bind(&mut __tmp_201),
                                    ParameterObject::bind(&mut __tmp_202),
                                    ParameterObject::bind(&mut __tmp_203),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_205 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_198, __tmp_204) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_198).bind_lvalue_const(),
                                    (__tmp_204).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_197))
            })
        };
        {
            temporary!(__tmp_209: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_210: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_211: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_212: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_208: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_214: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_206: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_206 = ((match (
                        (temporary!(
                            __tmp_208,
                            ({
                                temporary!(__tmp_209 = (v).begin());
                                temporary!(__tmp_210 = (v).end());
                                temporary!(
                                    __tmp_211,
                                    Addition::addition(
                                        (&raw mut __tmp_211),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(1_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_212,
                                    Addition::addition(
                                        (&raw mut __tmp_212),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                find_end_53(
                                    &raw mut __tmp_208,
                                    ParameterObject::bind(&mut __tmp_209),
                                    ParameterObject::bind(&mut __tmp_210),
                                    ParameterObject::bind(&mut __tmp_211),
                                    ParameterObject::bind(&mut __tmp_212),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_214 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_207, __tmp_213) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_207).bind_lvalue_const(),
                                    (__tmp_213).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_206))
            })
        };
        {
            temporary!(__tmp_218: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_219: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_217: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_221: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_215: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_215 = ((match (
                        (temporary!(
                            __tmp_217,
                            ({
                                temporary!(__tmp_218 = (v).begin());
                                temporary!(__tmp_219 = (v).end());
                                let _value: *const i32 = &(*(v).element((1_usize)));
                                search_n_54(
                                    &raw mut __tmp_217,
                                    ParameterObject::bind(&mut __tmp_218),
                                    ParameterObject::bind(&mut __tmp_219),
                                    2,
                                    LvalueRef::bind(_value),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_221 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_216, __tmp_220) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_216).bind_lvalue_const(),
                                    (__tmp_220).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_215))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_225: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_226: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_228: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_229: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_227: std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_224: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_231: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_222: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_222 = ((match (
                        (temporary!(
                            __tmp_224,
                            ({
                                temporary!(__tmp_225 = (v).begin());
                                temporary!(__tmp_226 = (v).end());
                                temporary!(__tmp_227, std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(&raw mut __tmp_227, ParameterObject::bind(temporary!(__tmp_228, Addition::addition((&raw mut __tmp_228), (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_229, Addition::addition((&raw mut __tmp_229), (& mut ((v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_hash_int_ >::default() , <std_equal_to_void_ >::default() ) );
                                search_55(
                                    &raw mut __tmp_224,
                                    ParameterObject::bind(&mut __tmp_225),
                                    ParameterObject::bind(&mut __tmp_226),
                                    LvalueRef::bind(&mut __tmp_227),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_231 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_223, __tmp_230) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_223).bind_lvalue_const(),
                                    (__tmp_230).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_222))
            })
        };
        {
            temporary!(__tmp_235: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_236: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_238: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_239: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_237: std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ = ZeroInitialization::zero_init());
            temporary!(__tmp_234: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_241: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_232: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_232 = ((match (
                        (temporary!(
                            __tmp_234,
                            ({
                                temporary!(__tmp_235 = (v).begin());
                                temporary!(__tmp_236 = (v).end());
                                temporary!(__tmp_237, std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__::constructor_1(&raw mut __tmp_237, ParameterObject::bind(temporary!(__tmp_238, Addition::addition((&raw mut __tmp_238), (& mut ((v ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) )) , ParameterObject::bind(temporary!(__tmp_239, Addition::addition((&raw mut __tmp_239), (& mut ((v ).begin() )).bind_lvalue_const(), (&(3_isize )).bind_lvalue_const()) )) , <std_equal_to_void_ >::default() ) );
                                search_56(
                                    &raw mut __tmp_234,
                                    ParameterObject::bind(&mut __tmp_235),
                                    ParameterObject::bind(&mut __tmp_236),
                                    LvalueRef::bind(&mut __tmp_237),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_241 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_233, __tmp_240) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_233).bind_lvalue_const(),
                                    (__tmp_240).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_232))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_245: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_246: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_247: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_248: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_244: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_250: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_242: i64 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_242 = ((match (
                        (temporary!(
                            __tmp_244,
                            ({
                                temporary!(__tmp_245 = (v).begin());
                                temporary!(__tmp_246 = (v).end());
                                temporary!(
                                    __tmp_247,
                                    Addition::addition(
                                        (&raw mut __tmp_247),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(2_isize)).bind_lvalue_const()
                                    )
                                );
                                temporary!(
                                    __tmp_248,
                                    Addition::addition(
                                        (&raw mut __tmp_248),
                                        (&mut ((v).begin())).bind_lvalue_const(),
                                        (&(3_isize)).bind_lvalue_const()
                                    )
                                );
                                find_first_of_57(
                                    &raw mut __tmp_244,
                                    ParameterObject::bind(&mut __tmp_245),
                                    ParameterObject::bind(&mut __tmp_246),
                                    ParameterObject::bind(&mut __tmp_247),
                                    ParameterObject::bind(&mut __tmp_248),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (temporary!(__tmp_250 = (v).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_243, __tmp_249) => {
                            {
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (__tmp_243).bind_lvalue_const(),
                                    (__tmp_249).bind_lvalue_const(),
                                );
                                __r
                            }
                        }
                    }) as i64)
                );
                P_12(LvalueRef::bind(&mut __tmp_242))
            })
        };
        {
            temporary!(__tmp_252: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_253: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_251: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_251 = ({
                        temporary!(__tmp_252 = (v).begin());
                        temporary!(__tmp_253 = (v).end());
                        let _first2: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = vector_rbegin_58 ( LvalueRef ::bind ( & mut v ) , ) ;
                        is_permutation_59(
                            ParameterObject::bind(&mut __tmp_252),
                            ParameterObject::bind(&mut __tmp_253),
                            _first2,
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_251))
            })
        };
        {
            temporary!(__tmp_255: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_256: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_257: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_258: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_254: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_254 = ({
                        temporary!(__tmp_255 = (v).begin());
                        temporary!(__tmp_256 = (v).end());
                        temporary!(__tmp_257 = (o).begin());
                        temporary!(__tmp_258 = (o).end());
                        is_permutation_60(
                            ParameterObject::bind(&mut __tmp_255),
                            ParameterObject::bind(&mut __tmp_256),
                            ParameterObject::bind(&mut __tmp_257),
                            ParameterObject::bind(&mut __tmp_258),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_254))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_260: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_261: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_259: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            P_14(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(__tmp_259, {
                        let __it = (temporary!(__tmp_260 = (v).begin()))
                            .bind_parameter_object()
                            .as_ptr();
                        let __last = (temporary!(__tmp_261 = (v).end()))
                            .bind_parameter_object()
                            .as_ptr();
                        Constructor::construct((&raw mut __tmp_259), (__it.bind_lvalue_const(),));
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
                                        (&raw mut __tmp_259).bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.bind_lvalue_const()),
                                ) {
                                    CopyAssignable::copy_assign(
                                        (&raw mut __tmp_259).bind_lvalue(),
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
            temporary!(__tmp_263: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_264: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_262: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            P_14(LvalueRef::bind(
                &(*((Indirection::indirection(
                    (temporary!(
                        __tmp_262,
                        ({
                            temporary!(__tmp_263 = (v).begin());
                            temporary!(__tmp_264 = (v).end());
                            min_element_61(
                                &raw mut __tmp_262,
                                ParameterObject::bind(&mut __tmp_263),
                                ParameterObject::bind(&mut __tmp_264),
                            )
                        })
                    ))
                    .bind_lvalue_const(),
                ))
                .as_ptr() as *mut i32)),
            ))
        };
        object!(
            p,
            ((RandomAccessIterator<i32>, RandomAccessIterator<i32>)),
            |p| {
                temporary!(__tmp_265: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_266: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_265 = (v).begin());
                    temporary!(__tmp_266 = (v).end());
                    minmax_element_62(
                        p,
                        ParameterObject::bind(&mut __tmp_265),
                        ParameterObject::bind(&mut __tmp_266),
                    )
                })
            }
        );
        P_14(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).0).bind_lvalue_const())).as_ptr() as *mut i32)),
        ));
        P_14(LvalueRef::bind(
            &(*((Indirection::indirection((&mut (p).1).bind_lvalue_const())).as_ptr() as *mut i32)),
        ));
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        {
            temporary!(__tmp_268: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_269: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_270: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_271: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_267: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_267 = ({
                        temporary!(__tmp_268 = (v).begin());
                        temporary!(__tmp_269 = (v).end());
                        temporary!(__tmp_270 = (o).begin());
                        temporary!(__tmp_271 = (o).end());
                        lexicographical_compare_63(
                            ParameterObject::bind(&mut __tmp_268),
                            ParameterObject::bind(&mut __tmp_269),
                            ParameterObject::bind(&mut __tmp_270),
                            ParameterObject::bind(&mut __tmp_271),
                        )
                    })
                );
                P_11(LvalueRef::bind(&mut __tmp_267))
            })
        };
        {
            temporary!(__tmp_273: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_274: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_275: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_276: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_272: bool = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_272 = (libcc2rs::is_lt(
                        ({
                            temporary!(__tmp_273 = (v).begin());
                            temporary!(__tmp_274 = (v).end());
                            temporary!(__tmp_275 = (o).begin());
                            temporary!(__tmp_276 = (o).end());
                            lexicographical_compare_three_way_64(
                                ParameterObject::bind(&mut __tmp_273),
                                ParameterObject::bind(&mut __tmp_274),
                                ParameterObject::bind(&mut __tmp_275),
                                ParameterObject::bind(&mut __tmp_276),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(&mut __tmp_272))
            })
        };
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
    }
    {
        object!(v, (CxxVector<i32>), |v| Constructor::construct(
            (v),
            ((values).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| Constructor::construct(
            (o),
            (((v).size()),)
        ));
        object!(w, (CxxVector<i32>), |w| Constructor::construct((w), ()));
        P_14(LvalueRef::bind({
            let __a: *const _ = (&mut *(v).element((0_usize)));
            let __b: *const _ = (&mut *(v).element((1_usize)));
            if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                __b
            } else {
                __a
            }
        }));
        {
            temporary!(__tmp_279: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_278: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_277: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_277 = ({
                        temporary!(
                            __tmp_278 = CxxInitializerList::new(
                                (temporary!(
                                    __tmp_279 = [
                                        (*(v).element((0_usize))),
                                        (*(v).element((1_usize))),
                                        (*(v).element((2_usize))),
                                    ]
                                ) as *const i32),
                                3
                            )
                        );
                        min_65(ParameterObject::bind(&mut __tmp_278))
                    })
                );
                P_14(LvalueRef::bind(&mut __tmp_277))
            })
        };
        P_14(LvalueRef::bind(
            (({
                let _value: *const i32 = &(*(v).element((0_usize)));
                let _low: *const i32 = &(*(v).element((1_usize)));
                let _high: *const i32 = if ((*(v).element((2_usize))) < (*(v).element((1_usize)))) {
                    (&mut (*(v).element((1_usize))) as *mut i32)
                } else {
                    (&mut (*(v).element((2_usize))) as *mut i32)
                };
                clamp_66(
                    LvalueRef::bind(_value),
                    LvalueRef::bind(_low),
                    LvalueRef::bind(_high),
                )
            })
            .as_ptr() as *const i32),
        ));
        object!(m, ((LvalueRef<Const<i32>>, LvalueRef<Const<i32>>)), |m| ({
            let _a: *const i32 = &(*(v).element((0_usize)));
            let _b: *const i32 = &(*(v).element((1_usize)));
            minmax_67(m, LvalueRef::bind(_a), LvalueRef::bind(_b))
        }));
        P_14(LvalueRef::bind(((m).0.as_ptr() as *const i32)));
        object!(l, ((i32, i32)), |l| {
            temporary!(__tmp_281: [ i32 ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_280: CxxInitializerList<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_280 = CxxInitializerList::new(
                        (temporary!(
                            __tmp_281 = [
                                (*(v).element((0_usize))),
                                (*(v).element((1_usize))),
                                (*(v).element((2_usize))),
                            ]
                        ) as *const i32),
                        3
                    )
                );
                minmax_68(l, ParameterObject::bind(&mut __tmp_280))
            })
        });
        P_14(LvalueRef::bind(&(l).1));
        show_16(LvalueRef::bind(&v));
        show_16(LvalueRef::bind(&o));
        show_16(LvalueRef::bind(&w));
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
        temporary!(__tmp_283: [ Vec<libc::c_char> ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_282: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_284: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_282,
                Constructor::construct(
                    (&raw mut __tmp_282),
                    ((&mut (CxxInitializerList::new(
                        (temporary!(
                            __tmp_283 = [
                                std::slice::from_raw_parts(
                                    (c"d".as_ptr()),
                                    (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"a".as_ptr()),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"e".as_ptr()),
                                    (0..).take_while(|&i| *(c"e".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    (c"c".as_ptr()),
                                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>),
                        6
                    )))
                        .bind_parameter_object(),)
                )
            );
            temporary!(
                __tmp_284 = std::slice::from_raw_parts(
                    (c"z".as_ptr()),
                    (0..).take_while(|&i| *(c"z".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            run_17(
                LvalueRef::bind(&mut __tmp_282),
                LvalueRef::bind(&mut __tmp_284),
            )
        })
    };
    {
        temporary!(__tmp_285: CxxVector<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_286: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_285,
                Constructor::construct(
                    (&raw mut __tmp_285),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([4, 2, 2, 1, 5, 3,]) as *const i32),
                        6
                    )))
                        .bind_parameter_object(),)
                )
            );
            temporary!(__tmp_286 = 9);
            run_43(
                LvalueRef::bind(&mut __tmp_285),
                LvalueRef::bind(&mut __tmp_286),
            )
        })
    };
    0
}
pub unsafe fn find_first_of_31(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
                    Constructor::construct((it), ((first2).bind_lvalue_const(),))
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
                            Constructor::construct((__return), ((first1).bind_rvalue(),));
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last1).bind_rvalue(),));
    return;
}
pub unsafe fn find_first_of_57(
    __return: *mut RandomAccessIterator<i32>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(
                    it,
                    (RandomAccessIterator<i32>),
                    |it| Constructor::construct((it), ((first2).bind_lvalue_const(),))
                );
                'loop_: while NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (last2).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                            as *mut i32))
                            == (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                                as *mut i32)))
                        {
                            Constructor::construct((__return), ((first1).bind_rvalue(),));
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last1).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_24(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<libc::c_char>>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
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
            Constructor::construct((__return), ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_50(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            == (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                as *mut i32)))
        {
            Constructor::construct((__return), ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_25(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut pred: std_less_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<libc::c_char>>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if ({
            let _a: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            let _b: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            std_less_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const pred ) , LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , )
        }) {
            Constructor::construct((__return), ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn adjacent_find_51(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: std_less_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        if ({
            let _a: *mut i32 = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            let _b: *mut i32 = &mut (*((Indirection::indirection((&mut next).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            std_less_void_::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(&raw const pred),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            Constructor::construct((__return), ((first).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_permutation_33(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let mut last2 : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ = first2 .clone() ;
    {
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first1).bind_lvalue_const(),))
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
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, (RandomAccessIterator<Vec<libc::c_char>>), |other| {
                        Constructor::construct((other), ((first1).bind_lvalue_const(),))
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
                if ((difference) != (0_i64)) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_59(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut last2 : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = first2 .clone() ;
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first1).bind_lvalue_const(),))
        );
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
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first1).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct((other), ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if ((*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32)))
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
                            if ( ( ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const other ) , ) ).as_ptr() as *mut i32 ) ) ) == ( ( * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ) { difference .prefix_dec() ;
}
                        }
                        std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(&raw mut other ) , ) ;
                    }
                }
                if ((difference) != (0_i64)) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_34(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let mut difference: i64 = 0_i64;
    {
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first1).bind_lvalue_const(),))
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
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first2).bind_lvalue_const(),))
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
    if ((difference) != (0_i64)) {
        return false;
    }
    {
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first1).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, (RandomAccessIterator<Vec<libc::c_char>>), |other| {
                        Constructor::construct((other), ((first1).bind_lvalue_const(),))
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
                    object!(other, (RandomAccessIterator<Vec<libc::c_char>>), |other| {
                        Constructor::construct((other), ((first2).bind_lvalue_const(),))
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
                if ((difference) != (0_i64)) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn is_permutation_60(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut difference: i64 = 0_i64;
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first1).bind_lvalue_const(),))
        );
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
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first2).bind_lvalue_const(),))
        );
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
    if ((difference) != (0_i64)) {
        return false;
    }
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first1).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct((other), ((first1).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last1).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if ((*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32)))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct((other), ((first2).bind_lvalue_const(),))
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (&mut other).bind_lvalue_const(),
                        (last2).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if ((*((Indirection::indirection((&mut other).bind_lvalue_const()))
                                .as_ptr() as *mut i32))
                                == (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                    .as_ptr() as *mut i32)))
                            {
                                difference.prefix_dec();
                            }
                        }
                        PrefixIncrement::prefix_increment((&mut other).bind_lvalue()).as_ptr();
                    }
                }
                if ((difference) != (0_i64)) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    return true;
}
pub unsafe fn search_26(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let s_first = (s_first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let s_last = (s_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while true {
        'for_body: {
            object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
                Constructor::construct((it), ((first).bind_lvalue_const(),))
            });
            {
                object!(s_it, (RandomAccessIterator<Vec<libc::c_char>>), |s_it| {
                    Constructor::construct((s_it), ((s_first).bind_lvalue_const(),))
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (&mut s_it).bind_lvalue_const(),
                            (s_last).bind_lvalue_const(),
                        ) {
                            Constructor::construct((__return), ((first).bind_rvalue(),));
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (&mut it).bind_lvalue_const(),
                            (last).bind_lvalue_const(),
                        ) {
                            Constructor::construct((__return), ((last).bind_rvalue(),));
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
pub unsafe fn search_52(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let s_first = (s_first.as_ptr() as *mut RandomAccessIterator<i32>);
    let s_last = (s_last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        'for_body: {
            object!(
                it,
                (RandomAccessIterator<i32>),
                |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
            );
            {
                object!(s_it, (RandomAccessIterator<i32>), |s_it| {
                    Constructor::construct((s_it), ((s_first).bind_lvalue_const(),))
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (&mut s_it).bind_lvalue_const(),
                            (s_last).bind_lvalue_const(),
                        ) {
                            Constructor::construct((__return), ((first).bind_rvalue(),));
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (&mut it).bind_lvalue_const(),
                            (last).bind_lvalue_const(),
                        ) {
                            Constructor::construct((__return), ((last).bind_rvalue(),));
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
pub unsafe fn search_n_28(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut n: i32,
    value: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let value = (value.as_ptr() as *const Vec<libc::c_char>);
    if ((n) <= (0)) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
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
        object!(start, (RandomAccessIterator<Vec<libc::c_char>>), |start| {
            Constructor::construct((start), ((first).bind_lvalue_const(),))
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
            if ((found) == (n)) {
                Constructor::construct((__return), ((&mut start).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn search_n_54(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    if ((n) <= (0)) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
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
        object!(start, (RandomAccessIterator<i32>), |start| {
            Constructor::construct((start), ((first).bind_lvalue_const(),))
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
            if ((found) == (n)) {
                Constructor::construct((__return), ((&mut start).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn find_end_27(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let s_first = (s_first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let s_last = (s_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal(
        (s_first).bind_lvalue_const(),
        (s_last).bind_lvalue_const(),
    ) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<Vec<libc::c_char>>),
        |result| Constructor::construct((result), ((last).bind_lvalue_const(),))
    );
    'loop_: while true {
        object!(found, (RandomAccessIterator<Vec<libc::c_char>>), |found| {
            temporary!(__tmp_287: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_288: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_289: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_290: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_287,
                    Constructor::construct((&raw mut __tmp_287), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_288,
                    Constructor::construct((&raw mut __tmp_288), ((last).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_289,
                    Constructor::construct((&raw mut __tmp_289), ((s_first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_290,
                    Constructor::construct((&raw mut __tmp_290), ((s_last).bind_lvalue_const(),))
                );
                search_26(
                    found,
                    ParameterObject::bind(&mut __tmp_287),
                    ParameterObject::bind(&mut __tmp_288),
                    ParameterObject::bind(&mut __tmp_289),
                    ParameterObject::bind(&mut __tmp_290),
                )
            })
        });
        if Cpp17EqualityComparable::is_equal(
            (&mut found).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            Constructor::construct((__return), ((&mut result).bind_rvalue(),));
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
pub unsafe fn find_end_53(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let s_first = (s_first.as_ptr() as *mut RandomAccessIterator<i32>);
    let s_last = (s_last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal(
        (s_first).bind_lvalue_const(),
        (s_last).bind_lvalue_const(),
    ) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<i32>), |result| {
        Constructor::construct((result), ((last).bind_lvalue_const(),))
    });
    'loop_: while true {
        object!(found, (RandomAccessIterator<i32>), |found| {
            temporary!(__tmp_291: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_292: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_293: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_294: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_291,
                    Constructor::construct((&raw mut __tmp_291), ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_292,
                    Constructor::construct((&raw mut __tmp_292), ((last).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_293,
                    Constructor::construct((&raw mut __tmp_293), ((s_first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_294,
                    Constructor::construct((&raw mut __tmp_294), ((s_last).bind_lvalue_const(),))
                );
                search_52(
                    found,
                    ParameterObject::bind(&mut __tmp_291),
                    ParameterObject::bind(&mut __tmp_292),
                    ParameterObject::bind(&mut __tmp_293),
                    ParameterObject::bind(&mut __tmp_294),
                )
            })
        });
        if Cpp17EqualityComparable::is_equal(
            (&mut found).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            Constructor::construct((__return), ((&mut result).bind_rvalue(),));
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
pub unsafe fn search_29(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let searcher = (searcher.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ );
    {
        temporary!(__tmp_296: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_297: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_295: (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) = ZeroInitialization::zero_init());
        Constructor::construct((__return), ((& mut ((*temporary!(__tmp_295, ( { temporary!(__tmp_296, Constructor::construct((&raw mut __tmp_296), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_297, Constructor::construct((&raw mut __tmp_297), ((last ).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_295 , ParameterObject::bind(& mut __tmp_296) , ParameterObject::bind(& mut __tmp_297) , ) } ) ) ) ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_30(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let searcher = (searcher.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ );
    {
        temporary!(__tmp_299: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_300: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_298: (RandomAccessIterator<Vec<libc::c_char>>, RandomAccessIterator<Vec<libc::c_char>>) = ZeroInitialization::zero_init());
        Constructor::construct((__return), ((& mut ((*temporary!(__tmp_298, ( { temporary!(__tmp_299, Constructor::construct((&raw mut __tmp_299), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_300, Constructor::construct((&raw mut __tmp_300), ((last ).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_298 , ParameterObject::bind(& mut __tmp_299) , ParameterObject::bind(& mut __tmp_300) , ) } ) ) ) ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_55(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let searcher = (searcher.as_ptr() as *const std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ );
    {
        temporary!(__tmp_302: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_303: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_301: (RandomAccessIterator<i32>, RandomAccessIterator<i32>) = ZeroInitialization::zero_init());
        Constructor::construct((__return), ((& mut ((*temporary!(__tmp_301, ( { temporary!(__tmp_302, Constructor::construct((&raw mut __tmp_302), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_303, Constructor::construct((&raw mut __tmp_303), ((last ).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_301 , ParameterObject::bind(& mut __tmp_302) , ParameterObject::bind(& mut __tmp_303) , ) } ) ) ) ).0 ).bind_rvalue(),))
    };
    return;
}
pub unsafe fn search_56(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ >>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let searcher = (searcher.as_ptr() as *const std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ );
    {
        temporary!(__tmp_305: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_306: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_304: (RandomAccessIterator<i32>, RandomAccessIterator<i32>) = ZeroInitialization::zero_init());
        Constructor::construct((__return), ((& mut ((*temporary!(__tmp_304, ( { temporary!(__tmp_305, Constructor::construct((&raw mut __tmp_305), ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_306, Constructor::construct((&raw mut __tmp_306), ((last ).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( * searcher ) ) , &raw mut __tmp_304 , ParameterObject::bind(& mut __tmp_305) , ParameterObject::bind(& mut __tmp_306) , ) } ) ) ) ).0 ).bind_rvalue(),))
    };
    return;
}pub unsafe fn unique_copy_23 ( first : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , last : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , mut out : std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return out;
    }
    let mut value: Vec<libc::c_char> = (*((Indirection::indirection((first).bind_lvalue_const()))
        .as_ptr() as *mut Vec<libc::c_char>))
        .clone();
    let _dtor_value = DestroyGuard::new(&raw mut value);
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) ) ) , LvalueRef ::bind ( & value ) , ) ;
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((&value)
                == (&(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))))
            {
                {
                    value = ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .clone());
                };
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ ) ) ) , LvalueRef ::bind ( & value ) , ) ;
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn unique_copy_49(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return out;
    }
    let mut value: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & value ) , ) ;
    std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(LvalueRef::bind(
        &raw mut out,
    ));
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((value)
                == (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                value = (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32));
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & value ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut out),
                );
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn is_sorted_until_22(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<libc::c_char>>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )),
            ) {
                Constructor::construct((__return), ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_until_48(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)))
            {
                Constructor::construct((__return), ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_21(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    return {
        temporary!(__tmp_308: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_309: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_307: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_307,
                ({
                    temporary!(
                        __tmp_308,
                        Constructor::construct(
                            (&raw mut __tmp_308),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_309,
                        Constructor::construct((&raw mut __tmp_309), ((last).bind_lvalue_const(),))
                    );
                    is_sorted_until_22(
                        &raw mut __tmp_307,
                        ParameterObject::bind(&mut __tmp_308),
                        ParameterObject::bind(&mut __tmp_309),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn is_sorted_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        temporary!(__tmp_311: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_312: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_310: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_310,
                ({
                    temporary!(
                        __tmp_311,
                        Constructor::construct(
                            (&raw mut __tmp_311),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_312,
                        Constructor::construct((&raw mut __tmp_312), ((last).bind_lvalue_const(),))
                    );
                    is_sorted_until_48(
                        &raw mut __tmp_310,
                        ParameterObject::bind(&mut __tmp_311),
                        ParameterObject::bind(&mut __tmp_312),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn sift_down_69(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && (libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(child as isize)).bind_lvalue_const(),
                    )
                    .as_ptr())
                    .compare_chars(
                        (*Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                        )
                        .as_ptr())
                        .chars(),
                    ),
                )),
            ))
        {
            child.prefix_inc();
        }
        if !(libcc2rs::is_lt(
            (StrongOrdering::from(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(parent as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .compare_chars(
                    (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(child as isize)).bind_lvalue_const(),
                    )
                    .as_ptr())
                    .chars(),
                ),
            )),
        )) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn sift_down_70(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ((*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
                < (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr()))
        {
            child.prefix_inc();
        }
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr()))
        {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_71(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_313: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_313,
                    Constructor::construct((&raw mut __tmp_313), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_69(ParameterObject::bind(&mut __tmp_313), _parent, _n)
            })
        };
    }
}
pub unsafe fn pop_heap_72(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_314: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_314,
                    Constructor::construct((&raw mut __tmp_314), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_70(ParameterObject::bind(&mut __tmp_314), _parent, _n)
            })
        };
    }
}
pub unsafe fn make_heap_73(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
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
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_315: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_315,
                        Constructor::construct(
                            (&raw mut __tmp_315),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_69(
                        ParameterObject::bind(&mut __tmp_315),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn make_heap_74(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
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
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_316: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_316,
                        Constructor::construct(
                            (&raw mut __tmp_316),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_70(
                        ParameterObject::bind(&mut __tmp_316),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn sort_heap_75(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_317: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                temporary!(__tmp_318: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_317,
                        Constructor::construct(
                            (&raw mut __tmp_317),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_318,
                        Constructor::construct((&raw mut __tmp_318), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_71(
                        ParameterObject::bind(&mut __tmp_317),
                        ParameterObject::bind(&mut __tmp_318),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_76(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_319: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_320: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_319,
                        Constructor::construct(
                            (&raw mut __tmp_319),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_320,
                        Constructor::construct((&raw mut __tmp_320), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_72(
                        ParameterObject::bind(&mut __tmp_319),
                        ParameterObject::bind(&mut __tmp_320),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn is_heap_until_20(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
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
        'loop_: while ((i) < (n)) {
            'for_body: {
                if libcc2rs::is_lt(
                    (StrongOrdering::from(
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
                    )),
                ) {
                    Addition::addition(
                        (__return),
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    );
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_heap_until_46(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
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
        'loop_: while ((i) < (n)) {
            'for_body: {
                if ((*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((i) - (1_isize)) / (2_isize))).bind_lvalue_const(),
                )
                .as_ptr())
                    < (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    )
                    .as_ptr()))
                {
                    Addition::addition(
                        (__return),
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const(),
                    );
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_heap_19(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    return {
        temporary!(__tmp_322: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_323: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_321: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_321,
                ({
                    temporary!(
                        __tmp_322,
                        Constructor::construct(
                            (&raw mut __tmp_322),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_323,
                        Constructor::construct((&raw mut __tmp_323), ((last).bind_lvalue_const(),))
                    );
                    is_heap_until_20(
                        &raw mut __tmp_321,
                        ParameterObject::bind(&mut __tmp_322),
                        ParameterObject::bind(&mut __tmp_323),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn is_heap_45(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        temporary!(__tmp_325: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_326: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_324: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_324,
                ({
                    temporary!(
                        __tmp_325,
                        Constructor::construct(
                            (&raw mut __tmp_325),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_326,
                        Constructor::construct((&raw mut __tmp_326), ((last).bind_lvalue_const(),))
                    );
                    is_heap_until_46(
                        &raw mut __tmp_324,
                        ParameterObject::bind(&mut __tmp_325),
                        ParameterObject::bind(&mut __tmp_326),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn partial_sort_copy_18(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    out_last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let out_last = (out_last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    object!(
        middle,
        (RandomAccessIterator<Vec<libc::c_char>>),
        |middle| Constructor::construct((middle), ((out).bind_lvalue_const(),))
    );
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut middle).bind_lvalue_const(),
        (out_last).bind_lvalue_const(),
    )) {
        'for_body: {
            match (
                (((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                (((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>) as *const Vec<libc::c_char>),
            ) {
                (__tmp_327, __tmp_328) => {
                    (*__tmp_327) = ((*__tmp_328).clone());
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
        Constructor::construct((__return), ((&mut middle).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_329: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_330: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_329,
                Constructor::construct((&raw mut __tmp_329), ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_330,
                Constructor::construct((&raw mut __tmp_330), ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_73(
                ParameterObject::bind(&mut __tmp_329),
                ParameterObject::bind(&mut __tmp_330),
            )
        })
    };
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )),
            ) {
                match (
                    (((Indirection::indirection((out).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>) as *mut Vec<libc::c_char>),
                    (((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>)
                        as *const Vec<libc::c_char>),
                ) {
                    (__tmp_331, __tmp_332) => {
                        (*__tmp_331) = ((*__tmp_332).clone());
                    }
                };
                {
                    temporary!(__tmp_333: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_333,
                            Constructor::construct(
                                (&raw mut __tmp_333),
                                ((out).bind_lvalue_const(),)
                            )
                        );
                        let _parent: i64 = (({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (&mut middle).bind_lvalue_const(),
                            );
                            __r
                        }) as i64);
                        let _n: i64 = (({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (out).bind_lvalue_const(),
                            );
                            __r
                        }) as i64);
                        sift_down_69(ParameterObject::bind(&mut __tmp_333), _parent, _n)
                    })
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    {
        temporary!(__tmp_334: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_335: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_334,
                Constructor::construct((&raw mut __tmp_334), ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_335,
                Constructor::construct((&raw mut __tmp_335), ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_75(
                ParameterObject::bind(&mut __tmp_334),
                ParameterObject::bind(&mut __tmp_335),
            )
        })
    };
    Constructor::construct((__return), ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn partial_sort_copy_44(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    out_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    let out_last = (out_last.as_ptr() as *mut RandomAccessIterator<i32>);
    object!(middle, (RandomAccessIterator<i32>), |middle| {
        Constructor::construct((middle), ((out).bind_lvalue_const(),))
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
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal(
        (&mut middle).bind_lvalue_const(),
        (out).bind_lvalue_const(),
    ) {
        Constructor::construct((__return), ((&mut middle).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_336: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_337: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_336,
                Constructor::construct((&raw mut __tmp_336), ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_337,
                Constructor::construct((&raw mut __tmp_337), ((&mut middle).bind_lvalue_const(),))
            );
            make_heap_74(
                ParameterObject::bind(&mut __tmp_336),
                ParameterObject::bind(&mut __tmp_337),
            )
        })
    };
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)))
            {
                (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) =
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32));
                {
                    temporary!(__tmp_338: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_338,
                            Constructor::construct(
                                (&raw mut __tmp_338),
                                ((out).bind_lvalue_const(),)
                            )
                        );
                        let _parent: i64 = (({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (&mut middle).bind_lvalue_const(),
                            );
                            __r
                        }) as i64);
                        let _n: i64 = (({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (&mut middle).bind_lvalue_const(),
                                (out).bind_lvalue_const(),
                            );
                            __r
                        }) as i64);
                        sift_down_70(ParameterObject::bind(&mut __tmp_338), _parent, _n)
                    })
                };
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    {
        temporary!(__tmp_339: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_340: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_339,
                Constructor::construct((&raw mut __tmp_339), ((out).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_340,
                Constructor::construct((&raw mut __tmp_340), ((&mut middle).bind_lvalue_const(),))
            );
            sort_heap_76(
                ParameterObject::bind(&mut __tmp_339),
                ParameterObject::bind(&mut __tmp_340),
            )
        })
    };
    Constructor::construct((__return), ((&mut middle).bind_rvalue(),));
    return;
}
pub unsafe fn min_39(
    __return: *mut Vec<libc::c_char>,
    list: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>);
    let mut result: *const Vec<libc::c_char> = (*list).begin();
    {
        let mut it: *const Vec<libc::c_char> = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if libcc2rs::is_lt((StrongOrdering::from((*it).compare_chars((*result).chars())))) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((*result).clone());
    return;
}
pub unsafe fn min_65(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*it) < (*result)) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return (*result);
}
pub unsafe fn minmax_41(
    __return: *mut (
        LvalueRef<Const<Vec<libc::c_char>>>,
        LvalueRef<Const<Vec<libc::c_char>>>,
    ),
    a: LvalueRef<Const<Vec<libc::c_char>>>,
    b: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let a = (a.as_ptr() as *const Vec<libc::c_char>);
    let b = (b.as_ptr() as *const Vec<libc::c_char>);
    if libcc2rs::is_lt((StrongOrdering::from((*b).compare_chars((*a).chars())))) {
        __return.write(((b).bind_lvalue_const(), (a).bind_lvalue_const()));
        return;
    }
    __return.write(((a).bind_lvalue_const(), (b).bind_lvalue_const()));
    return;
}
pub unsafe fn minmax_67(
    __return: *mut (LvalueRef<Const<i32>>, LvalueRef<Const<i32>>),
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    if ((*b) < (*a)) {
        __return.write(((b).bind_lvalue_const(), (a).bind_lvalue_const()));
        return;
    }
    __return.write(((a).bind_lvalue_const(), (b).bind_lvalue_const()));
    return;
}
pub unsafe fn minmax_42(
    __return: *mut (Vec<libc::c_char>, Vec<libc::c_char>),
    list: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>);
    let mut low: *const Vec<libc::c_char> = (*list).begin();
    let mut high: *const Vec<libc::c_char> = (*list).begin();
    {
        let mut it: *const Vec<libc::c_char> = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if libcc2rs::is_lt((StrongOrdering::from((*it).compare_chars((*low).chars())))) {
                    low = it;
                }
                if !(libcc2rs::is_lt((StrongOrdering::from((*it).compare_chars((*high).chars())))))
                {
                    high = it;
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((((*low).clone()), ((*high).clone())));
    return;
}
pub unsafe fn minmax_68(__return: *mut (i32, i32), list: ParameterObject<CxxInitializerList<i32>>) {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut low: *const i32 = (*list).begin();
    let mut high: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*it) < (*low)) {
                    low = it;
                }
                if !((*it) < (*high)) {
                    high = it;
                }
            }
            it.prefix_inc();
        }
    }
    __return.write(((*low), (*high)));
    return;
}
pub unsafe fn clamp_40(
    value: LvalueRef<Const<Vec<libc::c_char>>>,
    low: LvalueRef<Const<Vec<libc::c_char>>>,
    high: LvalueRef<Const<Vec<libc::c_char>>>,
) -> LvalueRef<Const<Vec<libc::c_char>>> {
    let value = (value.as_ptr() as *const Vec<libc::c_char>);
    let low = (low.as_ptr() as *const Vec<libc::c_char>);
    let high = (high.as_ptr() as *const Vec<libc::c_char>);
    return LvalueRef::bind(
        if libcc2rs::is_lt((StrongOrdering::from((*value).compare_chars((*low).chars())))) {
            (low)
        } else {
            (if libcc2rs::is_lt((StrongOrdering::from((*high).compare_chars((*value).chars())))) {
                (high)
            } else {
                (value)
            })
        },
    );
}
pub unsafe fn clamp_66(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = (value.as_ptr() as *const i32);
    let low = (low.as_ptr() as *const i32);
    let high = (high.as_ptr() as *const i32);
    return LvalueRef::bind(if ((*value) < (*low)) {
        (low)
    } else {
        (if ((*high) < (*value)) {
            (high)
        } else {
            (value)
        })
    });
}
pub unsafe fn min_element_35(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(
        result,
        (RandomAccessIterator<Vec<libc::c_char>>),
        |result| Constructor::construct((result), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((&mut result).bind_lvalue_const()))
                                .as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )),
            ) {
                CopyAssignable::copy_assign(
                    (&mut result).bind_lvalue(),
                    (first).bind_lvalue_const(),
                )
                .as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn min_element_61(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<i32>), |result| {
        Constructor::construct((result), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((&mut result).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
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
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn minmax_element_36(
    __return: *mut (
        RandomAccessIterator<Vec<libc::c_char>>,
        RandomAccessIterator<Vec<libc::c_char>>,
    ),
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    object!(low, (RandomAccessIterator<Vec<libc::c_char>>), |low| {
        Constructor::construct((low), ((first).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<Vec<libc::c_char>>), |high| {
        Constructor::construct((high), ((first).bind_lvalue_const(),))
    });
    {
        object!(it, (RandomAccessIterator<Vec<libc::c_char>>), |it| {
            Constructor::construct((it), ((first).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if libcc2rs::is_lt(
                    (StrongOrdering::from(
                        (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .compare_chars(
                                (*((Indirection::indirection((&mut low).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>))
                                    .chars(),
                            ),
                    )),
                ) {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !(libcc2rs::is_lt(
                    (StrongOrdering::from(
                        (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut Vec<libc::c_char>))
                            .compare_chars(
                                (*((Indirection::indirection((&mut high).bind_lvalue_const()))
                                    .as_ptr()
                                    as *mut Vec<libc::c_char>))
                                    .chars(),
                            ),
                    )),
                )) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    __return.write((((low).clone()), ((high).clone())));
    return;
}
pub unsafe fn minmax_element_62(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    object!(low, (RandomAccessIterator<i32>), |low| {
        Constructor::construct((low), ((first).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<i32>), |high| {
        Constructor::construct((high), ((first).bind_lvalue_const(),))
    });
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    __return.write((((low).clone()), ((high).clone())));
    return;
}
pub unsafe fn lexicographical_compare_37(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                (first1).bind_lvalue_const(),
                (last1).bind_lvalue_const(),
            )) || (libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )),
            )) {
                return true;
            }
            if libcc2rs::is_lt(
                (StrongOrdering::from(
                    (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>))
                        .compare_chars(
                            (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                                as *mut Vec<libc::c_char>))
                                .chars(),
                        ),
                )),
            ) {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn lexicographical_compare_63(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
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
            if ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn lexicographical_compare_three_way_77(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        'for_body: {
            let mut order: libcc2rs::StrongOrdering = ({
                let _t_: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                let _u_: *mut Vec<libc::c_char> =
                    &mut (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                        as *mut Vec<libc::c_char>));
                std_compare_three_way :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const comp ) , LvalueRef ::bind ( _t_ ) , LvalueRef ::bind ( _u_ ) , )
            });
            if !(libcc2rs::is_eq((order))) {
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
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
pub unsafe fn lexicographical_compare_three_way_78(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        'for_body: {
            let mut order: libcc2rs::StrongOrdering = ({
                let _t_: *mut i32 = &mut (*((Indirection::indirection((first1).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                let _u_: *mut i32 = &mut (*((Indirection::indirection((first2).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                std_compare_three_way::operator_call_1_int_ref_int_ref(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_t_),
                    LvalueRef::bind(_u_),
                )
            });
            if !(libcc2rs::is_eq((order))) {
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
        (libcc2rs::STRONG_ORDERING_GREATER)
    } else {
        if NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        ) {
            (libcc2rs::STRONG_ORDERING_LESS)
        } else {
            (libcc2rs::STRONG_ORDERING_EQUAL)
        }
    };
}
pub unsafe fn lexicographical_compare_three_way_38(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_341: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_342: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_343: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_344: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_341,
                Constructor::construct((&raw mut __tmp_341), ((first1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_342,
                Constructor::construct((&raw mut __tmp_342), ((last1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_343,
                Constructor::construct((&raw mut __tmp_343), ((first2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_344,
                Constructor::construct((&raw mut __tmp_344), ((last2).bind_lvalue_const(),))
            );
            lexicographical_compare_three_way_77(
                ParameterObject::bind(&mut __tmp_341),
                ParameterObject::bind(&mut __tmp_342),
                ParameterObject::bind(&mut __tmp_343),
                ParameterObject::bind(&mut __tmp_344),
                <std_compare_three_way>::default(),
            )
        });
    };
}
pub unsafe fn lexicographical_compare_three_way_64(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> libcc2rs::StrongOrdering {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_345: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_346: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_347: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_348: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_345,
                Constructor::construct((&raw mut __tmp_345), ((first1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_346,
                Constructor::construct((&raw mut __tmp_346), ((last1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_347,
                Constructor::construct((&raw mut __tmp_347), ((first2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_348,
                Constructor::construct((&raw mut __tmp_348), ((last2).bind_lvalue_const(),))
            );
            lexicographical_compare_three_way_78(
                ParameterObject::bind(&mut __tmp_345),
                ParameterObject::bind(&mut __tmp_346),
                ParameterObject::bind(&mut __tmp_347),
                ParameterObject::bind(&mut __tmp_348),
                <std_compare_three_way>::default(),
            )
        });
    };
}pub unsafe fn vector_rbegin_32 ( self_: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______{
    let self_ = (self_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    {
        temporary!(__tmp_349: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_349 = (( * self_ ) ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rbegin_58(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = (self_.as_ptr() as *mut CxxVector<i32>);
    {
        temporary!(__tmp_350: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_350 = (( * self_ ) ).end() )) ) ;
            __v
        };
    };
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = (t.as_ptr() as *mut Self ); let u = (u.as_ptr() as *mut Self ); swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type IndirectionResult = LvalueRef<(Vec<libc::c_char>, i64) >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Vec<libc::c_char>, i64) > { let a = (a.as_ptr() as *const Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut (Vec<libc::c_char>, i64) ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = (a.as_ptr() as *mut Self ); LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a = (a.as_ptr() as *mut Self ); __return .write ( Self :: operator_post_inc_7 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type IndirectionResult = LvalueRef<(i32, i64)>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(i32, i64)> {
        let a = (a.as_ptr() as *const Self);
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
        let a = (a.as_ptr() as *mut Self);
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
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); __return .write ( ( * args ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
