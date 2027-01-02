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
pub struct std_identity {
    __empty: EmptyObject,
}
impl std_identity {
    pub unsafe fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<libc::c_char>,
    ) -> LvalueRef<libc::c_char> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut libc::c_char;
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_identity;
        let t_ = t_.as_ptr() as *mut i32;
        return LvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_equal_to {
    __empty: EmptyObject,
}
impl std_ranges_equal_to {
    pub unsafe fn operator_call_1_char_ref_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<libc::c_char>,
        u_: LvalueRef<libc::c_char>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges_equal_to;
        let t_ = t_.as_ptr() as *mut libc::c_char;
        let u_ = u_.as_ptr() as *mut libc::c_char;
        return ((*t_) as i32) == ((*u_) as i32);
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
pub static mut default_sentinel_0: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unreachable_sentinel_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_in_place_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { pub __base : EmptyBase< std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > , pub __base_1 : EmptyBase< std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > , pub __base_2 : EmptyBase< std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > , _M_current : std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , _M_length : i64 , }
impl std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { pub unsafe fn constructor_1(this: *mut Self, ) { std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_1(&raw mut (*this)._M_current) ;
(&raw mut (*this)._M_length).write(0_i64 ); } pub unsafe fn constructor_2(this: *mut Self, mut i_: std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , mut n_: i64 , ) { (&raw mut (*this)._M_current).write(i_ .clone() ); (&raw mut (*this)._M_length).write(n_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } } pub unsafe fn base_5 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >> { let this =  this.as_ptr() as *const std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ; return LvalueRef ::bind ( & ( * this ) . _M_current ) ;
} pub unsafe fn count ( this: LvalueRef<Const<Self>> , ) -> i64 { let this =  this.as_ptr() as *const std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ; return ( * this ) . _M_length ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *mut std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ; let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( & mut ( * ((std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *const std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ; let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( & mut ( * ((std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > { let this =  this.as_ptr() as *mut std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ; let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
( * this ) . _M_length .prefix_dec() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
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
    }    pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ( * this ) .clone() ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return old.clone();
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { base_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , }
impl std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_1(&raw mut (*this).base_) ;
} pub unsafe fn constructor_2(this: *mut Self, mut base: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , ) { (&raw mut (*this).base_).write(base .clone() ); } pub unsafe fn base ( this: LvalueRef<Const<Self>> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this =  this.as_ptr() as *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; return ( * this ) . base_ .clone() ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; let mut position : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator = ( * this ) . base_ .clone() ;
;
;
std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_dec_11 ( LvalueRef::bind(&raw mut position ) , ) ;
return LvalueRef ::bind ( & mut ( * ((std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this =  this.as_ptr() as *mut std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_dec_11 ( LvalueRef::bind(&raw mut ( * this ) . base_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>,
    b: LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ;
    let b =  b.as_ptr() as *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ;
    return {
        temporary!(__tmp_2: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_3 = std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_3(LvalueRef::bind(&mut __tmp_2), LvalueRef::bind(&mut __tmp_3))
        }
    };
}
pub unsafe fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<i32>  ,  temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<i32>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn make_reverse_iterator_5(
    it: ParameterObject<RandomAccessIterator<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_8, Constructor::construct( &raw mut __tmp_8 , ((it ).bind_lvalue_const(),)) )) ) ;
            __v
        };
    };
}pub unsafe fn make_reverse_iterator_6 ( mut it : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
    return {
        let mut __v: std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  = ZeroInitialization::zero_init();
        std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_2(&raw mut __v, it .clone() ) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    unsafe fn __concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<i32>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_rvalue(),));
    }
    pub unsafe fn base_6(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
        let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        return LvalueRef::bind(&(*this).base_);
    }
}
impl IteratorTraits
    for std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = RandomAccessIterator<i32>;
    type Reference = RvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_7(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(&raw mut __r, ( (std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const RandomAccessIterator<i32>   ).bind_lvalue_const(), ( (std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const RandomAccessIterator<i32>   ).bind_lvalue_const());
        __r
    };
}
pub unsafe fn make_move_iterator_8(
    it: ParameterObject<RandomAccessIterator<i32>>,
) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_9, Constructor::construct( &raw mut __tmp_9 , ((it ).bind_rvalue(),)) )) ) ;
            __v
        };
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
pub unsafe fn __invoke_9(__return: *mut CxxVector<i32>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(*mut CxxVector<i32>)>(0).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(__return: *mut CxxVector<i64>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(*mut CxxVector<i64>)>(0).call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: LvalueRef<FnPtr<Generic>>,
    args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args =  args.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
    {
        return ( * f ) .spec::<fn(std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ,) -> i32 >(0) .call (   * args   , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    f: LvalueRef<FnPtr<Generic>>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(*mut std_set_int__std_less_int___std_allocator_int__)>(0)
            .call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: LvalueRef<std_identity>,
    args: LvalueRef<libc::c_char>,
) -> LvalueRef<libc::c_char> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut libc::c_char)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<libc::c_char>,
    args_2: LvalueRef<libc::c_char>,
) -> bool {
    let f = f.as_ptr() as *mut std_ranges_equal_to;
    let args_1 = args_1.as_ptr() as *mut libc::c_char;
    let args_2 = args_2.as_ptr() as *mut libc::c_char;
    {
        return {
            let _t_: *mut libc::c_char = args_1;
            let _u_: *mut libc::c_char = args_2;
            std_ranges_equal_to::operator_call_1_char_ref_char_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    __return: *mut Vec<libc::c_char>,
    f: LvalueRef<FnPtr<Generic>>,
    args: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let args =  args.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
    {
        ( * f ) .spec::<fn(*mut Vec<libc::c_char> ,std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ,)>(0) .call ( __return , ( * args ) .clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_16(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    f: LvalueRef<FnPtr<Generic>>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    {
        (*f).spec::<fn(*mut CxxVector<Vec<libc::c_char>>)>(0)
            .call(__return);
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_17(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = f.as_ptr() as *mut std_identity;
    let args = args.as_ptr() as *mut i32;
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_18(f: LvalueRef<*mut FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_ptr() as *mut *mut FnPtr<fn(i32) -> bool>;
    let args = args.as_ptr() as *mut i32;
    {
        return reference_wrapper_operator_Call_19(LvalueRef::bind(f), LvalueRef::bind(args))
            as bool;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_20(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_21(
    f: LvalueRef<Const<FnPtr<Generic>>>,
    args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> i32 {
    let f = f.as_ptr() as *const FnPtr<Generic>;
    let args =  args.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
    {
        return ( * f ) .spec::<fn(std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ,) -> i32 >(0) .call (   * args   , ) ;
    }
    panic!("ub: non-void function does not return a value")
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
pub struct std___cpp2rust_indices__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple__ {
    __empty: EmptyObject,
}
impl std_tuple__ {
    pub unsafe fn swap_4(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_ptr() as *mut std_tuple__;
        let _a0 = _a0.as_ptr() as *mut std_tuple__;
    }
    pub unsafe fn swap_5(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<std_tuple__>>) {
        let this = this.as_ptr() as *const std_tuple__;
        let _a0 = _a0.as_ptr() as *const std_tuple__;
    }
}
pub unsafe fn __cpp2rust_apply_22(
    __return: *mut CxxVector<i32>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __invoke_9(__return, LvalueRef::bind(f));
    return;
}
pub unsafe fn __cpp2rust_apply_23(
    __return: *mut CxxVector<i64>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __invoke_10(__return, LvalueRef::bind(f));
    return;
}
pub unsafe fn __cpp2rust_apply_24(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __invoke_12(__return, LvalueRef::bind(f));
    return;
}
pub unsafe fn __cpp2rust_apply_25(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __invoke_16(__return, LvalueRef::bind(f));
    return;
}
pub unsafe fn apply_26(
    __return: *mut CxxVector<i32>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __cpp2rust_apply_22(
        __return,
        LvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
pub unsafe fn apply_27(
    __return: *mut CxxVector<i64>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __cpp2rust_apply_23(
        __return,
        LvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
pub unsafe fn apply_28(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __cpp2rust_apply_24(
        __return,
        LvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
pub unsafe fn apply_29(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_ptr() as *mut FnPtr<Generic>;
    let t = t.as_ptr() as *mut std_tuple__;
    __cpp2rust_apply_25(
        __return,
        LvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices__>::default(),
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_31(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_32(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_33(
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
pub unsafe fn __cpp2rust_same_allocator_34(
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
pub unsafe fn __cpp2rust_takes_memory_35(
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
pub unsafe fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_37(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __to_unsigned_like_38(mut t_: i64) -> u64 {
    return t_ as u64;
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
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_long__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i64>,
        t_: LvalueRef<CxxVector<i64>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<i64>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        {
            {
                return std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::begin(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            {
                return std_ranges_chunk_view_std_ranges_iota_view_int__int__::begin_5(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int__>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            {
                return std_ranges_chunk_view_std_ranges_iota_view_int__int__::begin_5(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        {
            {
                return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * t_ ) . __base ) , ) ;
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::begin_5(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ;
        {
            {
                return std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::begin_6(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ = t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::begin_5 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::begin ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
        let this = this.as_ptr() as *const std_ranges___access__Begin;
        let t_ =  t_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
        {
            {
                return std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::begin_6 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::end_9(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_long__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i64>,
        t_: LvalueRef<CxxVector<i64>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<i64>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        {
            {
                return std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::end_9(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            {
                return std_ranges_chunk_view_std_ranges_iota_view_int__int__::end_7(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int__>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            {
                return std_ranges_chunk_view_std_ranges_iota_view_int__int__::end_7(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        {
            {
                return std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * t_ ) . __base ) , ) ;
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
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        {
            {
                std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::end_7(LvalueRef::bind(&raw mut (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::end_8(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ;
        {
            {
                return std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
        t_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ = t_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ;
        {
            {
                return std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
        {
            {
                return std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::end ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
        let this = this.as_ptr() as *const std_ranges___access__End;
        let t_ =  t_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
        {
            {
                return std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::end_8 ( LvalueRef::bind(&raw mut ( * t_ ) ) , ) ;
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
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ =  t_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                return std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> u32 {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            {
                return std_ranges_iota_view_int__int_::size(LvalueRef::bind(&raw const (*t_)));
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> usize {
        let this = this.as_ptr() as *const std_ranges___access__Size;
        let t_ = t_.as_ptr() as *const std_ranges_single_view_char_;
        {
            {
                return std_ranges_single_view_char_::size();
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
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: EmptyObject,
}
impl std_ranges___access__Empty {
    unsafe fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> bool {
        let this = this.as_ptr() as *const std_ranges___access__Empty;
        let t_ = t_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            return std_ranges_view_interface_std_ranges_single_view_char__::empty_7(
                LvalueRef::bind(
                    &raw mut (*(&raw const (*t_).__base)
                        .cast_mut()
                        .cast::<std_ranges_view_interface_std_ranges_single_view_char__>()),
                ),
            );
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
}
pub static mut begin_39: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_40: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_41: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_42: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_43: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_tuple____ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_chunk_view_std_ranges_iota_view_int__int___ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_char__ {
    __empty: EmptyObject,
}
impl std_ranges_view_interface_std_ranges_single_view_char__ {
    unsafe fn _M_derived_1(this: LvalueRef<Self>) -> LvalueRef<std_ranges_single_view_char_> {
        let this = this.as_ptr() as *mut std_ranges_view_interface_std_ranges_single_view_char__;
        const _: () = assert!(true, "derived_from<_Derived, view_interface<_Derived>>");;
        const _: () = assert!(true, "view<_Derived>");;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(this, std_ranges_single_view_char_, __base)
                as *mut std_ranges_single_view_char_)),
        );
    }
    pub unsafe fn empty_7(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr() as *mut std_ranges_view_interface_std_ranges_single_view_char__;
        return (std_ranges___access__Size::operator_call_2_class_std_ranges_single_view_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_41))),
            LvalueRef::bind(
                (std_ranges_view_interface_std_ranges_single_view_char__::_M_derived_1(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut std_ranges_single_view_char_,
            ),
        )) == (0_usize);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CBegin {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CEnd {
    __empty: EmptyObject,
}
pub static mut cbegin_44: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_45: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: EmptyObject,
}
impl std_ranges___advance_fn {
    pub unsafe fn operator_call_1_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        mut n_: i64,
    ) {
        let this = this.as_ptr() as *const std_ranges___advance_fn;
        let it_ = it_.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        {
            std_ranges_iota_view_int__int___Iterator::operator_add_assign(
                LvalueRef::bind(&raw mut (*it_)),
                n_ as isize,
            );
        }
    }
    pub unsafe fn operator_call_2_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        mut bound_: std_ranges_iota_view_int__int___Iterator,
    ) {
        let this = this.as_ptr() as *const std_ranges___advance_fn;
        let it_ = it_.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        {
            MoveAssignable::move_assign((it_).bind_lvalue(), (&mut bound_).bind_rvalue()).as_ptr();
        }
    }
    pub unsafe fn operator_call_3_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        mut n_: i64,
        mut bound_: std_ranges_iota_view_int__int___Iterator,
    ) -> i64 {
        let this = this.as_ptr() as *const std_ranges___advance_fn;
        let it_ = it_.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        {
            let diff_: isize = {
                let _x_: *const std_ranges_iota_view_int__int___Iterator = &bound_;
                operator_sub_46(LvalueRef::bind(_x_), LvalueRef::bind(it_))
            };
            if (diff_) == (0_isize) {
                return n_;
            } else if if (diff_) > (0_isize) {
                (n_ as isize) >= (diff_)
            } else {
                (n_ as isize) <= (diff_)
            } {
                std_ranges___advance_fn :: operator_call_2_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind(&raw const (   * this   ) ) , LvalueRef ::bind ( it_ ) , bound_ , ) ;
                return ((n_ as isize) - (diff_)) as i64;
            } else if (n_) != (0_i64) {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind(&raw const (   * this   ) ) , LvalueRef ::bind ( it_ ) , n_ , ) ;
                return 0_i64;
            } else {
                std::hint::cold_path();
                return 0_i64;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut advance_47: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: EmptyObject,
}
impl std_ranges___distance_fn {
    pub unsafe fn operator_call_3_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> i64 {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            return   std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_41)) ) , LvalueRef ::bind ( r_ ) , ) as i64   ;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_3_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> i64 {
        let this = this.as_ptr() as *const std_ranges___distance_fn;
        let r_ = r_.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            return   std_ranges___access__Size :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_41)) ) , LvalueRef ::bind ( r_ ) , ) as i64   ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut distance_48: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: EmptyObject,
}
pub static mut prev_49: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub value : *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , }
impl std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub value : *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , }
impl std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { unsafe { std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { value : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_construct_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; let args =  args.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; ( * this ) . _M_payload . value =  Box::leak(Box::new(( * args ) .clone() )) as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_   ;
( * this ) . _M_engaged = true ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub _M_payload : std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { unsafe { std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , _M_engaged : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; return ( * this ) . _M_payload . _M_engaged ;
} pub unsafe fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *const std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind ( & mut ( * ( * this ) . _M_payload . _M_payload . value ) ) ;
} pub unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . _M_payload . _M_payload . value = std::ptr::null_mut() ;
( * this ) . _M_payload . _M_engaged = false ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub _M_payload : std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn _M_reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . _M_payload . _M_payload . value = std::ptr::null_mut() ;
( * this ) . _M_payload . _M_engaged = false ;
} }
impl Destructible for std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; { let __p = ( * this ) . _M_payload . _M_payload . value ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { unsafe { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
pub static mut __is_span_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_span_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { (&raw mut (*this)._M_begin).write(i_ ); (&raw mut (*this)._M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_52: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_
{
    __empty: EmptyObject,
}
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64) {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ > , _M_begin : std_ranges_iota_view_int__int___Iterator , _M_end : std_ranges_iota_view_int__int___Iterator , _M_size : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ , }
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_begin).write(<std_ranges_iota_view_int__int___Iterator >::default() ); (&raw mut (*this)._M_end).write(<std_ranges_iota_view_int__int___Iterator >::default() ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this =  this.as_ptr() as *const std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; return ( * this ) . _M_begin ;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this =  this.as_ptr() as *const std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; return ( * this ) . _M_end ;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this =  this.as_ptr() as *const std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ; { return __to_unsigned_like_38 (   ( { let _x_: *const std_ranges_iota_view_int__int___Iterator  = & ( * this ) . _M_end ; let _y_: *const std_ranges_iota_view_int__int___Iterator  = & ( * this ) . _M_begin ; operator_sub_46 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( _y_ ) , ) } ) as i64   , ) ;
} panic!("ub: non-void function does not return a value") } }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, i_: ParameterObject<RandomAccessIterator<libc::c_char> >, s_: ParameterObject<RandomAccessIterator<libc::c_char> >, ) { let i_ =  i_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let s_ =  s_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; Constructor::construct( &raw mut (*this)._M_begin , ((i_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this)._M_end , ((s_ ).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_53: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_
{
    __empty: EmptyObject,
}
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ { pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64 , ) { } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > , _M_begin : RandomAccessIterator<libc::c_char> , _M_end : RandomAccessIterator<libc::c_char> , _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ , }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_begin).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; Constructor::construct( __return , ((& ( * this ) . _M_begin ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ; Constructor::construct( __return , ((& ( * this ) . _M_end ).bind_lvalue_const(),)) ;
return ;
;
} }
pub unsafe fn get_54(
    __return: *mut RandomAccessIterator<libc::c_char>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
    {
        std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * r_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn get_55(
    __return: *mut RandomAccessIterator<libc::c_char>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
    {
        std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * r_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub static mut __is_subrange_56: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___find_if_fn {
    __empty: EmptyObject,
}
impl std_ranges___find_if_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: *mut FnPtr<fn(i32) -> bool>,
        mut proj_: std_identity,
    ) {
        let first_ = first_.as_ptr() as *mut RandomAccessIterator<i32>;
        let last_ = last_.as_ptr() as *mut RandomAccessIterator<i32>;
        let this = this.as_ptr() as *const std_ranges___find_if_fn;
        'loop_: while (NotEqualComparable::is_not_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        )) && (!(__invoke_18(
            LvalueRef::bind(&mut pred_),
            LvalueRef::bind(
                (__invoke_17(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first_).bind_lvalue_const())).as_ptr()
                            as *mut i32)),
                    ),
                ))
                .as_ptr() as *mut i32,
            ),
        ) as bool))
        {
            PrefixIncrement::prefix_increment((first_).bind_lvalue()).as_ptr();
        }
        Constructor::construct(__return, ((first_).bind_rvalue(),));
        return;
    }
}
pub static mut find_if_57: std::cell::LazyCell<std_ranges___find_if_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___find_if_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___search_fn {
    __empty: EmptyObject,
}
impl std_ranges___search_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_ptr_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<libc::c_char> > , last1_ : ParameterObject<RandomAccessIterator<libc::c_char> > , mut first2_ : *mut libc::c_char , mut last2_ : *mut libc::c_char , mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let first1_ = first1_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last1_ = last1_.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_ranges___search_fn;
        if (Cpp17EqualityComparable::is_equal(
            (first1_).bind_lvalue_const(),
            (last1_).bind_lvalue_const(),
        )) || ((first2_) == (last2_))
        {
            {
                temporary!(__tmp_10: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_10, Constructor::construct( &raw mut __tmp_10 , ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_11, Constructor::construct( &raw mut __tmp_11 , ((first1_ ).bind_lvalue_const(),)) )) ) ;
                    __v
                };
            };
        }
        'loop_: while true {
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    (first1_).bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_12: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_13: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_12, Constructor::construct( &raw mut __tmp_12 , ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_13, Constructor::construct( &raw mut __tmp_13 , ((first1_ ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if {
                    let _args_1: *mut libc::c_char = (__invoke_13(
                        LvalueRef::bind(&mut proj1_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first1_).bind_lvalue_const()))
                                .as_ptr()
                                as *mut libc::c_char)),
                        ),
                    ))
                    .as_ptr()
                        as *mut libc::c_char;
                    let _args_2: *mut libc::c_char = (__invoke_13(
                        LvalueRef::bind(&mut proj2_),
                        LvalueRef::bind(&mut (*first2_)),
                    ))
                    .as_ptr()
                        as *mut libc::c_char;
                    __invoke_14(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                } {
                    break;
                }
                PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
            }
            object!(cur1_, RandomAccessIterator<libc::c_char>, |cur1_| {
                Constructor::construct(cur1_, ((first1_).bind_lvalue_const(),))
            });
            let mut cur2_: *mut libc::c_char = first2_;
            'loop_: while true {
                if (*cur2_.prefix_inc()) == (last2_) {
                    {
                        temporary!(__tmp_14: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_15: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_14, Constructor::construct( &raw mut __tmp_14 , ((first1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct( &raw mut __tmp_15 , ((PrefixIncrement::prefix_increment((& mut cur1_ ).bind_lvalue()).as_ptr() ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((&mut cur1_).bind_lvalue()).as_ptr())
                        .bind_lvalue_const(),
                    (last1_).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_16: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_17: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        return {
                            let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_16, Constructor::construct( &raw mut __tmp_16 , ((& mut cur1_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_17, Constructor::construct( &raw mut __tmp_17 , ((& mut cur1_ ).bind_lvalue_const(),)) )) ) ;
                            __v
                        };
                    };
                }
                if !(({
                    let _args_1: *mut libc::c_char = (__invoke_13(
                        LvalueRef::bind(&mut proj1_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut cur1_).bind_lvalue_const()))
                                .as_ptr()
                                as *mut libc::c_char)),
                        ),
                    ))
                    .as_ptr()
                        as *mut libc::c_char;
                    let _args_2: *mut libc::c_char =
                        (__invoke_13(LvalueRef::bind(&mut proj2_), LvalueRef::bind(&mut (*cur2_))))
                            .as_ptr() as *mut libc::c_char;
                    __invoke_14(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) as bool)
                {
                    PrefixIncrement::prefix_increment((first1_).bind_lvalue()).as_ptr();
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______class_std_ranges_single_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, r2_: LvalueRef<std_ranges_single_view_char_ >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges___search_fn;
        let r1_ =  r1_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  ;
        let r2_ = r2_.as_ptr() as *mut std_ranges_single_view_char_;
        {
            temporary!(__tmp_18: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_19: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            return {
                let __object = &raw const (*this);
                temporary!(__tmp_18, std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_18 , LvalueRef ::bind ( r1_ ) , ) );
                temporary!(__tmp_19, std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_19 , LvalueRef ::bind ( r1_ ) , ) );
                let _first2_: *mut libc::c_char  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r2_ ) , ) ;
                let _last2_: *mut libc::c_char  = std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( r2_ ) , ) ;
                let _proj1_: std_identity = proj1_;
                let _proj2_: std_identity = proj2_;
                std_ranges___search_fn :: operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_ptr_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_18) , ParameterObject::bind(& mut __tmp_19) , _first2_ , _last2_ , pred_ , _proj1_ , _proj2_ , )
            };
        };
    }
}
pub static mut search_58: std::cell::LazyCell<std_ranges___search_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___search_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_std_tuple___ {
    _M_value: std_tuple__,
}
impl std_ranges___detail___box_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_ptr() as *mut std_tuple__;
        (&raw mut (*this)._M_value).write(*t_);
    }
}
impl Default for std_ranges___detail___box_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_std_tuple___ {
                _M_value: <std_tuple__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ {
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(lambda! ( Generic , {} , | mut part : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , | -> i32 { let mut sum : i32 = 0 ;
;
;
{ ;
let mut __begin0 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const part ) , ) ;
;
;
let mut __end0 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const part ) , ) ;
;
;
'loop_: while ! (   { let _x_: *const std_ranges_iota_view_int__int___Iterator  = & __begin0 ; operator_eq_59 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & __end0 ) , ) }   ) { 'for_body: { let mut x : i32 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ;
;
;
sum += x ;
} std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
} } return sum ;
} ) );
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = t_.as_ptr() as *mut FnPtr<Generic>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<Generic>>> {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_char_ {
    _M_value: libc::c_char,
}
impl std_ranges___detail___box_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<libc::c_char>) {
        let t_ = t_.as_ptr() as *mut libc::c_char;
        (&raw mut (*this)._M_value).write(*t_);
    }
    pub unsafe fn operator_arrow_16(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges___detail___box_char_;
        return &mut (*this)._M_value;
    }
    pub unsafe fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges___detail___box_char_;
        return &(*this)._M_value;
    }
}
impl Default for std_ranges___detail___box_char_ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_char_ {
                _M_value: (0 as libc::c_char),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ {
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(lambda! ( Generic , {} , | __return: *mut Vec<libc::c_char> , mut word : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , | { { temporary!(__tmp_20: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_21: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_22: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_20, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const word ) , &raw mut __tmp_20 , ) ); temporary!(__tmp_21, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const word ) , &raw mut __tmp_21 , ) ); temporary!(__tmp_22 = CxxAllocator::zero_init() ); basic_string_construct_60 ( __return , ParameterObject::bind(& mut __tmp_20) , ParameterObject::bind(& mut __tmp_21) , LvalueRef ::bind ( & mut __tmp_22 ) , ) }   } ;
return ;
;
} ) );
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = t_.as_ptr() as *mut FnPtr<Generic>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<Generic>>> {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__;
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ {
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            unsafe {
                return ((x) % (2)) != (0);
            }
        }));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = t_.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__;
        return true;
    }
    pub unsafe fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this = this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__;
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_std_tuple___ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_std_tuple____>,
    _M_value: std_ranges___detail___box_std_tuple___,
}
impl std_ranges_single_view_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_ptr() as *mut std_tuple__;
        std_ranges___detail___box_std_tuple___::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
}
impl Default for std_ranges_single_view_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_std_tuple___ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default(),
                ),
                _M_value: <std_ranges___detail___box_std_tuple___>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_char_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_single_view_char__>,
    _M_value: std_ranges___detail___box_char_,
}
impl std_ranges_single_view_char_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<libc::c_char>) {
        let t_ = t_.as_ptr() as *mut libc::c_char;
        std_ranges___detail___box_char_::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
    pub unsafe fn begin_5(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this));
    }
    pub unsafe fn begin_6(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_11(LvalueRef::bind(this));
    }
    pub unsafe fn end_7(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_10(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn end_8(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges_single_view_char_::data_11(LvalueRef::bind(this)).offset((1) as isize);
    }
    pub unsafe fn size() -> usize {
        return 1_usize;
    }
    pub unsafe fn data_10(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_ranges_single_view_char_;
        return std_ranges___detail___box_char_::operator_arrow_16(LvalueRef::bind(
            &raw mut (*this)._M_value,
        ));
    }
    pub unsafe fn data_11(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_ranges_single_view_char_;
        return std_ranges___detail___box_char_::operator_arrow_17(LvalueRef::bind(
            &raw const (*this)._M_value,
        ));
    }
}
impl Default for std_ranges_single_view_char_ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_char_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_single_view_char__>::default(),
                ),
                _M_value: <std_ranges___detail___box_char_>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        unsafe { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub unsafe fn operator_eq_59(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return ((*x_)._M_value) == ((*y_)._M_value);
}
pub unsafe fn operator_cmp_61(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_value),
        &((*y_)._M_value),
    ));
}
pub unsafe fn operator_add_62(
    mut i_: std_ranges_iota_view_int__int___Iterator,
    mut n_: isize,
) -> std_ranges_iota_view_int__int___Iterator {
    std_ranges_iota_view_int__int___Iterator::operator_add_assign(LvalueRef::bind(&raw mut i_), n_);
    return i_;
}
pub unsafe fn operator_sub_46(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> isize {
    let x_ = x_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let y_ = y_.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    {
        {
            return ((*x_)._M_value as isize) - ((*y_)._M_value as isize);
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int___Iterator {
    pub __base: EmptyBase<std_ranges___detail___iota_view_iter_cat_int_>,
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value_: i32) {
        (&raw mut (*this)._M_value).write(value_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
        return (*this)._M_value;
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        (*this)._M_value.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        let mut tmp_: std_ranges_iota_view_int__int___Iterator = *this;
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        return tmp_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n_: isize,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_ptr() as *mut std_ranges_iota_view_int__int___Iterator;
        {
            (*this)._M_value = (((*this)._M_value as isize) + n_) as i32;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_iota_view_int__int___Iterator {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_iota_view_int__int___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int___Iterator {
                __base: EmptyBase::new(<std_ranges___detail___iota_view_iter_cat_int_>::default()),
                _M_value: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_iota_view_int__int_ {
    pub __base: EmptyBase<std_ranges_view_interface_std_ranges_iota_view_int__int__>,
    _M_value: i32,
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut value_: i32, mut bound_: i32) {
        (&raw mut (*this)._M_value).write(value_);
        (&raw mut (*this)._M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_value);
            __v
        };
    }
    pub unsafe fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_iota_view_int__int___Iterator = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int___Iterator::constructor_2(&raw mut __v, (*this)._M_bound);
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.as_ptr() as *const std_ranges_iota_view_int__int_;
        {
            return ((*this)._M_bound as u32).wrapping_sub((*this)._M_value as u32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_iota_view_int__int_ {
                __base: EmptyBase::new(
                    <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                ),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Single {
    __empty: EmptyObject,
}
impl std_ranges_views__Single {
    pub unsafe fn operator_call_1_class_std_tuple__(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<std_tuple__>,
    ) -> std_ranges_single_view_std_tuple___ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut std_tuple__;
        return {
            let mut __v: std_ranges_single_view_std_tuple___ = ZeroInitialization::zero_init();
            std_ranges_single_view_std_tuple___::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
    pub unsafe fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<libc::c_char>,
    ) -> std_ranges_single_view_char_ {
        let this = this.as_ptr() as *const std_ranges_views__Single;
        let e_ = e_.as_ptr() as *mut libc::c_char;
        return {
            let mut __v: std_ranges_single_view_char_ = ZeroInitialization::zero_init();
            std_ranges_single_view_char_::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
}
pub static mut single_63: std::cell::LazyCell<std_ranges_views__Single> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Single>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Iota {
    __empty: EmptyObject,
}
impl std_ranges_views__Iota {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__Iota;
        let e_ = e_.as_ptr() as *mut i32;
        let f_ = f_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init();
            std_ranges_iota_view_int__int_::constructor_3(&raw mut __v, *e_, *f_);
            __v
        };
    }
}
pub static mut iota_64: std::cell::LazyCell<std_ranges_views__Iota> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Iota>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_
{
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this)._M_args).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector___ > , pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {
    pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_vector____class_std_ranges_iota_view_int__int_(
        __return: *mut CxxVector<i32>,
        self__: RvalueRef<
            std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__,
        >,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let self__ = self__.as_ptr()
            as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        let mut forwarder_: FnPtr<Generic> = lambda!(
            Generic,
            {
                let r_: *mut std_ranges_iota_view_int__int_ = r_;
            },
            |__return: *mut CxxVector<i32>| {
                {
                    temporary!(__tmp_23: std_ranges___detail__To2_std_vector_ = ZeroInitialization::zero_init());
                    std_ranges___detail__To2_std_vector_ :: operator_call_1_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind(& ( * (temporary!(__tmp_23 = <std_ranges___detail__To2_std_vector_ >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , )
                };
                return;
            }
        );
        apply_26(
            __return,
            LvalueRef::bind(&mut forwarder_),
            RvalueRef::bind(&mut (*self__)._M_args),
        );
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , ) { (&raw mut (*this)._M_args).write(<std_tuple__ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long_____ > , pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_long______class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( __return: *mut CxxVector<i64> , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ >, r_: RvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) { let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____  ; let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ; let mut forwarder_ : FnPtr<Generic> = lambda! ( Generic , { let r_ : *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = r_ ;
} , | __return: *mut CxxVector<i64> , | { { temporary!(__tmp_24: std_ranges___detail__To_std_vector_long__std_allocator_long___ = ZeroInitialization::zero_init());std_ranges___detail__To_std_vector_long__std_allocator_long___ :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( LvalueRef::bind(& ( * (temporary!(__tmp_24 = <std_ranges___detail__To_std_vector_long__std_allocator_long___ >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , ) } ;
return ;
;
} ) ;
;
;
apply_27 ( __return , LvalueRef ::bind ( & mut forwarder_ ) , RvalueRef ::bind ( & mut ( * self__ ) . _M_args ) , ) ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        return {
            temporary!(__tmp_25: std_ranges_views__Chunk = ZeroInitialization::zero_init());
            std_ranges_views__Chunk::operator_call_1_class_std_ranges_iota_view_int__int__long(
                LvalueRef::bind(&(*(temporary!(__tmp_25 = <std_ranges_views__Chunk>::default())))),
                RvalueRef::bind(r_),
                (*this)._M_arg as i64,
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<Generic>  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32___ > , pub _M_arg : FnPtr<Generic> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub unsafe fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__  ; let r_ =  r_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__  ; return { temporary!(__tmp_26: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____const_class__lambda_at_ranges_piped_to_containers_cpp_20_32__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_26 = <std_ranges_views__Transform >::default() ) ) ) ) , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this)._M_args).write(<std_tuple__>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set___ > , pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_set____class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__(
        __return: *mut std_set_int__std_less_int___std_allocator_int__,
        self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__>,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    ) {
        let self__ = self__.as_ptr()
            as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
        let mut forwarder_: FnPtr<Generic> = lambda!(
            Generic,
            {
                let r_ : *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ = r_ ;
            },
            |__return: *mut std_set_int__std_less_int___std_allocator_int__| {
                {
                    temporary!(__tmp_27: std_ranges___detail__To2_std_set_ = ZeroInitialization::zero_init());
                    std_ranges___detail__To2_std_set_ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__ ( LvalueRef::bind(& ( * (temporary!(__tmp_27 = <std_ranges___detail__To2_std_set_ >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , )
                };
                return;
            }
        );
        apply_28(
            __return,
            LvalueRef::bind(&mut forwarder_),
            RvalueRef::bind(&mut (*self__)._M_args),
        );
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<libc::c_char>) {
        let arg_ = arg_.as_ptr() as *mut libc::c_char;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__char__ > , pub _M_arg : libc::c_char , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__,
        r_: LvalueRef<Vec<libc::c_char>>,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_;
        let r_ = r_.as_ptr() as *mut Vec<libc::c_char>;
        {
            temporary!(__tmp_28: std_ranges_views__Split = ZeroInitialization::zero_init());
            std_ranges_views__Split::operator_call_1_class_std_basic_string_char__ref_const_char_ref(
                LvalueRef::bind(&(*(temporary!(__tmp_28 = <std_ranges_views__Split>::default())))),
                __return,
                LvalueRef::bind(r_),
                LvalueRef::bind(&(*this)._M_arg),
            )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<Generic>  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60___ > , pub _M_arg : FnPtr<Generic> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___ ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ , r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__  ; let r_ =  r_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; { temporary!(__tmp_29: std_ranges_views__Transform = ZeroInitialization::zero_init());std_ranges_views__Transform :: operator_call_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____const_class__lambda_at_ranges_piped_to_containers_cpp_32_60__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_29 = <std_ranges_views__Transform >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , ) { (&raw mut (*this)._M_args).write(<std_tuple__ >::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ > , pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub unsafe fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_class_std_basic_string_char________class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( __return: *mut CxxVector<Vec<libc::c_char>> , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ; let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; let mut forwarder_ : FnPtr<Generic> = lambda! ( Generic , { let r_ : *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ = r_ ;
} , | __return: *mut CxxVector<Vec<libc::c_char>> , | { { temporary!(__tmp_30: std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ = ZeroInitialization::zero_init());std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( LvalueRef::bind(& ( * (temporary!(__tmp_30 = <std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() ) ) ) ) , __return , RvalueRef ::bind ( r_ ) , ) } ;
return ;
;
} ) ;
;
;
apply_29 ( __return , LvalueRef ::bind ( & mut forwarder_ ) , RvalueRef ::bind ( & mut ( * self__ ) . _M_args ) , ) ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ =  arg_.as_ptr() as *mut FnPtr<fn(i32 ,) -> bool >  ; (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25___ > , pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ , r_: LvalueRef<CxxVector<i32> >, ) { let this =  this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__  ; let r_ =  r_.as_ptr() as *mut CxxVector<i32>  ; { temporary!(__tmp_31: std_ranges_views__Filter = ZeroInitialization::zero_init());std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_31 = <std_ranges_views__Filter >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_ptr() as *mut i32;
        (&raw mut (*this)._M_arg).write(*arg_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { pub __base : EmptyBase< std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ > , pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    ) {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
        let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
        {
            temporary!(__tmp_32: std_ranges_views__Take = ZeroInitialization::zero_init());
            std_ranges_views__Take :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref_long ( LvalueRef::bind(& ( * (temporary!(__tmp_32 = <std_ranges_views__Take >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) ,   ( * this ) . _M_arg as i64   , )
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long_____
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__char__
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25___
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{
    __empty: EmptyObject,
}
pub unsafe fn operator_bitor_71(
    __return: *mut CxxVector<i32>,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__>,
) {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let self__ = self__.as_ptr()
        as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_vector____class_std_ranges_iota_view_int__int_ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}
pub unsafe fn operator_bitor_72(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_ptr() as *mut CxxVector<i32>;
    let self__ = self__.as_ptr() as *const std_ranges_views__Reverse;
    return std_ranges_views__Reverse::operator_call_1_class_std_vector_int__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}
pub unsafe fn operator_bitor_73(
    __return: *mut CxxVector<i64>,
    r_: RvalueRef<
        std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ >,
) {
    let r_ = r_.as_ptr()
        as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____  ;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_long______class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}
pub unsafe fn operator_bitor_74(
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_>,
) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}pub unsafe fn operator_bitor_75 ( r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__{
    let r_ = r_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
    return std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___ ( LvalueRef::bind(&raw const ( * self__ ) ) , RvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_76(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__>,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
    let self__ = self__.as_ptr()
        as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ =
            self__;
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_set____class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}
pub unsafe fn operator_bitor_77(
    __return: *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__,
    r_: LvalueRef<Vec<libc::c_char>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_>,
) {
    let r_ = r_.as_ptr() as *mut Vec<libc::c_char>;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_;
    std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_78(
    __return: *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__,
    r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__  ;
    std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_79(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  ;
    {
        let _self__: *mut std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = self__ ;
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_class_std_basic_string_char________class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( __return , RvalueRef ::bind ( _self__ ) , RvalueRef ::bind ( r_ ) , )
    };
    return;
}
pub unsafe fn operator_bitor_80(
    __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
) {
    let r_ = r_.as_ptr() as *mut CxxVector<i32>;
    let self__ =  self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_81(
    __return: *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___,
    r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
    let self__ = self__.as_ptr() as *const std_ranges_views__Reverse;
    std_ranges_views__Reverse :: operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__ ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , RvalueRef ::bind ( r_ ) , ) ;
    return;
}
pub unsafe fn operator_bitor_82(
    __return: *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____,
    r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
    let self__ =
        self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_;
    std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_39_25_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_;
        let args_ = args_.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_20_32_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<Generic>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }    pub unsafe fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_32_60_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__{
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_;
        let args_ = args_.as_ptr() as *mut FnPtr<Generic>;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    pub unsafe fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<libc::c_char>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_;
        let args_ = args_.as_ptr() as *mut libc::c_char;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    __empty: EmptyObject,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
        let this = this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_;
        let args_ = args_.as_ptr() as *mut i32;
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this)._M_r).write(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub __base: EmptyBase<
        std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
    _M_r: *mut CxxVector<i32>,
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___;
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
}
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<Vec<libc::c_char>>) {
        let t_ = t_.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this)._M_r).write(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , _M_r : *mut Vec<libc::c_char> , }
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =  this.as_ptr() as *const std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  ;
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
}
pub static mut _S_has_simple_call_op_83: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__All {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_>,
    __empty: EmptyObject,
}
impl std_ranges_views__All {
    pub unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_iota_view_int__int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                return {
                    let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___ =
                        ZeroInitialization::zero_init();
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(
                        &raw mut __v,
                        LvalueRef::bind(r_),
                    );
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            return *r_;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Vec<libc::c_char>>,
    ) -> std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ = r_.as_ptr() as *mut Vec<libc::c_char>;
        {
            {
                return {
                    let mut __v: std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___  = ZeroInitialization::zero_init();
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__,
        r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ;
        {
            std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(__return, RvalueRef::bind(r_ )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
        {
            std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(__return, RvalueRef::bind(r_ )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__All;
        let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
        {
            __return.write((*r_).clone());
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut all_84: std::cell::LazyCell<std_ranges_views__All> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__All>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub __base : std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} pub unsafe fn operator_assign_6 ( this: LvalueRef<Self> , mut val_ : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____ ( LvalueRef::bind(&raw mut ( * this ) . __base . _M_payload ) , RvalueRef ::bind ( & mut val_ ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; return std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ;
} pub unsafe fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; return LvalueRef ::bind (  (std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(&raw const ( * this ) . __base ) , ) ).as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_   ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__  ; std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub __base : std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() ); } pub unsafe fn constructor_3(this: *mut Self, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >, ) { let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; (&raw mut (*this).__base).write(<std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() ); std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; let other_ =  other_.as_ptr() as *const std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; if   (  other_   ) != ( ( this ) .cast_const() )   { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this =  this.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  ; std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * this ) . __base ) , ) ;
std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(&raw mut ( * other_ ) . __base ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { unsafe { std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { __base : <std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >,
    ) {
        let other_ =  other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        (&raw mut (*this)._M_offset).write(-1_i32 as i64);
        assign!((*this) = RvalueRef(*other_));
    }
    pub unsafe fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this =  this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        return ((*this)._M_offset) >= (0_i64);
    }
    pub unsafe fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this =  this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        let r_ = r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            Addition::addition( __return , (temporary!(__tmp_33, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_33 , LvalueRef ::bind ( r_ ) , ) )).bind_lvalue_const(), (&(  ( * this ) . _M_offset as isize   )).bind_lvalue_const())
        };
        return;
    }
    pub unsafe fn _M_set(
        this: LvalueRef<Self>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
        it_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) {
        let this =  this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        let r_ = r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___;
        let it_ = it_.as_ptr() as *const RandomAccessIterator<i32>;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ( * this ) . _M_offset =   ( match ( temporary!(__tmp_35, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_35 , LvalueRef ::bind ( r_ ) , ) ) as *const RandomAccessIterator<i32>  ,) { (tmp_34_,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (it_ ).bind_lvalue_const(), (tmp_34_ ).bind_lvalue_const()); __r} } } ) as i64
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this =  this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ; let other_ =  other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____  ; ( * this ) . _M_offset = ( * other_ ) . _M_offset ;
( * other_ ) . _M_offset =   - 1_i32 as i64   ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub __base : std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_2(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_3(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    __empty: EmptyObject,
}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub unsafe fn operator_eq_3(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  ;
    let y_ =  y_.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  ;
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { pub __base : EmptyBase< std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ > , _M_current : RandomAccessIterator<i32> , _M_parent : *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ , }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ =  current_.as_ptr() as *mut RandomAccessIterator<i32>  ; Constructor::construct( &raw mut (*this)._M_current , ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this =  this.as_ptr() as *const std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  ; return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} pub unsafe fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > { let this =  this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  ; let mut __do_while = true ;
'loop_: while __do_while || ( ! (   { let _f: *mut FnPtr<fn(i32 ,) -> bool >  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ; let _args: *mut i32  = & mut ( * ((Indirection::indirection((& mut ( * this ) . _M_current ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_20 ( LvalueRef ::bind ( _f ) , LvalueRef ::bind ( _args ) , ) }   ) ) { __do_while = false ;
PrefixDecrement::prefix_decrement((& mut ( * this ) . _M_current ).bind_lvalue()).as_ptr() ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ > , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_pred : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut pred_: FnPtr<fn(i32 ,) -> bool > , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this =  this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ; if std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { { temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_36,   { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_36 , LvalueRef ::bind ( _r_ ) , ) }   )) ) ;
__v } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_,  RandomAccessIterator<i32>  , |it_| { temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut find_if_57)) ; temporary!(__tmp_37, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_37 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); temporary!(__tmp_38, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_38 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); let _pred_: *mut FnPtr<fn(i32 ,) -> bool >  = ref_85 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,) -> bool > ) ) ) , ) ; std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ ( LvalueRef::bind(__object) , it_ , ParameterObject::bind(& mut __tmp_37) , ParameterObject::bind(& mut __tmp_38) , _pred_ , <std_identity >::default() , ) }    }); ;
;
  { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & it_ ) , ) }   ;
{ temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_39, Constructor::construct( &raw mut __tmp_39 , ((& mut it_ ).bind_rvalue(),)) )) ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this =  this.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ; { { temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator  = ZeroInitialization::zero_init(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_40, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_40 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub static mut _S_arity_86: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_87: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Filter {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Filter {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Filter;
        let r_ = r_.as_ptr() as *mut CxxVector<i32>;
        let p_ = p_.as_ptr() as *const FnPtr<fn(i32) -> bool>;
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_2(__return, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * p_ ) .copy_from() ) ;
        return;
    }
}
pub static mut filter_88: std::cell::LazyCell<std_ranges_views__Filter> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Filter>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_
{
    _M_end: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { _M_end : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_
{
    _M_end: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { _M_end : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , } } } }
pub unsafe fn operator_eq_89(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*x_)._M_current;
        let _y_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*y_)._M_current;
        operator_eq_90(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn operator_cmp_91(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*x_)._M_current;
        let _y_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*y_)._M_current;
        operator_cmp_92(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_93(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> i32 {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ;
    {
        return std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ > , _M_current : std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , _M_parent : *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ , mut current_: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , ) { (&raw mut (*this)._M_current).write(current_ ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ; return { temporary!(__tmp_41: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let _f: *mut FnPtr<Generic>  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<Generic> ) ) ; temporary!(__tmp_41 = std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_11 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_41 ) , ) }   } ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  ; std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ >::default() ) , _M_current : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , _M_parent : std::ptr::null_mut() , } } } }
pub unsafe fn operator_cmp_94(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_  ;
    return {
        let _x_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*x_)._M_current;
        let _y_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
            &(*y_)._M_current;
        operator_cmp_92(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ > , _M_current : std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , _M_parent : *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_  ; return { temporary!(__tmp_42: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let _f: *const FnPtr<Generic>  = & ( * ((std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<Generic> ) ) ; temporary!(__tmp_42 = std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_21 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_42 ) , ) }   } ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { fn default() -> Self { unsafe { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { __base : EmptyBase::new ( <std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ >::default() ) , _M_current : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , _M_parent : std::ptr::null() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___ > , pub _M_base : std_ranges_chunk_view_std_ranges_iota_view_int__int__ , _M_fun : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_chunk_view_std_ranges_iota_view_int__int__ , mut fun_: FnPtr<Generic> , ) { (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ; return { let mut __v: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ; return { let mut __v: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_
{
    __empty: EmptyObject,
}
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_true_
{
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Sentinel_false_ { _M_end : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_1(&raw mut (*this)._M_end) ;
} }
pub unsafe fn operator_eq_95(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ;
    let y_ =  y_.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ;
    return {
        let _x_: *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  = & ( * x_ ) . _M_current ;
        let _y_: *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  = & ( * y_ ) . _M_current ;
        operator_eq_96(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn iter_move_97(
    __return: *mut Vec<libc::c_char>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
) {
    let i_ =  i_.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ;
    {
        std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const ( * i_ ) ) , __return , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { pub __base : EmptyBase< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ > , _M_current : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , _M_parent : *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> ForwardIteratorTag { { { { return ForwardIteratorTag ;
} } } panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_1(this: *mut Self, ) { std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_1(&raw mut (*this)._M_current) ;
(&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ , mut current_: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , ) { (&raw mut (*this)._M_current).write(current_ .clone() ); (&raw mut (*this)._M_parent).write(parent_ ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , __return: *mut Vec<libc::c_char> , ) { let this =  this.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ; { temporary!(__tmp_43: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let _f: *mut FnPtr<Generic>  = & mut ( * ((std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<Generic> ) ) ; temporary!(__tmp_43 = std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_deref ( LvalueRef::bind(&raw const ( * this ) . _M_current ) , ) ); __invoke_15 ( __return , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( & mut __tmp_43 ) , ) }   } ;
return ;
;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ > { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ; std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ; let mut tmp_ : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ = ( * this ) .clone() ;
;
;
std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
return tmp_ .clone() ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<libc::c_char> ; type Pointer = () ; type Reference = Vec<libc::c_char> ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60___ > , pub _M_base : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ , _M_fun : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, mut fun_: FnPtr<Generic> , ) { let base_ =  base_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; return { let mut __v: std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this =  this.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; return { let mut __v: std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_::constructor_2(&raw mut __v, this , std_ranges___access__End :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_5(&raw mut (*this)._M_base, LvalueRef::bind(& ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_fun).write(( * _a0 ) . _M_fun .clone() ); } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_fun).write(( * _a0 ) . _M_fun .clone() ); } }
pub static mut _S_arity_98: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_99: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Transform {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Transform {
    pub unsafe fn operator_call_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____const_class__lambda_at_ranges_piped_to_containers_cpp_20_32__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, f_: LvalueRef<Const<FnPtr<Generic> >>, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__{
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ = r_.as_ptr() as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        let f_ = f_.as_ptr() as *const FnPtr<Generic>;
        return {
            let mut __v: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  = ZeroInitialization::zero_init();
            std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_2(&raw mut __v,   * r_   , ( * f_ ) .copy_from() ) ;
            __v
        };
    }
    pub unsafe fn operator_call_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____const_class__lambda_at_ranges_piped_to_containers_cpp_32_60__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__,
        r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
        f_: LvalueRef<Const<FnPtr<Generic>>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Transform;
        let r_ =  r_.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ;
        let f_ = f_.as_ptr() as *const FnPtr<Generic>;
        {
            temporary!(__tmp_44: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ = ZeroInitialization::zero_init());
            std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_44, std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(&raw mut __tmp_44, RvalueRef::bind(r_ )) )) , ( * f_ ) .copy_from() )
        };
        return;
    }
}
pub static mut transform_100: std::cell::LazyCell<std_ranges_views__Transform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Transform>::default() });
pub unsafe fn operator_eq_101(
    y_: LvalueRef<Const<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >>,
    x_: LvalueRef<Const<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ >>,
) -> bool {
    let y_ =  y_.as_ptr() as *const std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  ;
    let x_ =  x_.as_ptr() as *const std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_  ;
    return (   ( std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::count ( LvalueRef::bind(&raw const ( * y_ ) ) , ) ) == ( 0_i64 )   ) || (   { let _a: *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_  =  (std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::base_5 ( LvalueRef::bind(&raw const ( * y_ ) ) , ) ).as_ptr() as *const std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_   ; operator_eq_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & ( * x_ ) . _M_end ) , ) }   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { _M_end : std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { pub unsafe fn constructor_1(this: *mut Self, ) { std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_1(&raw mut (*this)._M_end) ;
} pub unsafe fn constructor_2(this: *mut Self, mut end_: std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , ) { (&raw mut (*this)._M_end).write(end_ .clone() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____ > , pub _M_base : std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ , _M_count : i64 , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ { pub unsafe fn constructor_2(this: *mut Self, base_: ParameterObject<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, mut count_: i64 , ) { let base_ =  base_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(base_ )) ;
(&raw mut (*this)._M_count).write(count_ ); } pub unsafe fn begin_5 ( this: LvalueRef<Self> , ) -> std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { let this =  this.as_ptr() as *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____  ; { return { let mut __v: std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  = ZeroInitialization::zero_init(); std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::constructor_2(&raw mut __v, std_ranges___access__Begin :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ( * this ) . _M_count ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { let this =  this.as_ptr() as *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____  ; { return { let mut __v: std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_  = ZeroInitialization::zero_init(); std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_::constructor_2(&raw mut __v, std_ranges___access__End :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____  ; std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_count).write(( * _a0 ) . _M_count ); } }
pub static mut __is_empty_view_102: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_empty_view_103: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_104: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_105: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_106: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_107: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_repeat_view_108: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_109: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_110: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__long ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, mut n_ : i64 , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr() as *const std_ranges_views__Take;
        let r_ =  r_.as_ptr() as *mut std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  ;
        {
            {
                {
                    temporary!(__tmp_46: i64 = ZeroInitialization::zero_init());
                    n_ =   * match ( temporary!(__tmp_46 = std_ranges___distance_fn :: operator_call_3_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_48)) ) , LvalueRef ::bind ( r_ ) , ) ) as *const i64  ,) { (tmp_45_,) => { {let __a: *const _ =  tmp_45_  ; let __b: *const _ =  & mut n_  ; if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } }
                };
                let mut begin_ : std_ranges_iota_view_int__int___Iterator = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r_ ) , ) ;
                let mut end_: std_ranges_iota_view_int__int___Iterator = {
                    let _i_: std_ranges_iota_view_int__int___Iterator = begin_;
                    operator_add_62(_i_, n_ as isize)
                };
                {
                    {
                        {
                            return {
                                let mut __v: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                                std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, begin_ , end_ ) ;
                                __v
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref_long(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
        mut n_: i64,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Take;
        let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ;
        {
            {
                {
                    {
                        temporary!(__tmp_47: std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ = ZeroInitialization::zero_init());
                        std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_47 = ( * r_ ) .clone() )) , n_ )
                    };
                    return;
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_111: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
pub static mut _S_arity_112: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_113: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (true) || ((false) && (true)) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__LazySplit {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_>,
    __empty: EmptyObject,
}
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { pub unsafe fn constructor_3_1(this: *mut Self, r_: LvalueRef<Vec<libc::c_char> >, mut e_: libc::c_char , ) { let r_ =  r_.as_ptr() as *mut Vec<libc::c_char>  ; (&raw mut (*this)._M_base).write(std_ranges_views__All :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut all_84)) ) , LvalueRef ::bind ( r_ ) , ) ); (&raw mut (*this)._M_pattern).write(std_ranges_views__Single :: operator_call_1_char ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut single_63)) ) , RvalueRef ::bind ( & mut e_ ) , ) ); (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); } }
pub unsafe fn operator_eq_96(
    x_: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator >>,
) -> bool {
    let x_ =  x_.as_ptr() as *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  ;
    let y_ =  y_.as_ptr() as *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  ;
    return (Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_cur).bind_lvalue_const(),
        (&(*y_)._M_cur).bind_lvalue_const(),
    )) && (((*x_)._M_trailing_empty as i32) == ((*y_)._M_trailing_empty as i32));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { _M_parent : *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ , _M_cur : RandomAccessIterator<libc::c_char> , _M_next : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , _M_trailing_empty : bool , }
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); (&raw mut (*this)._M_cur).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(&raw mut (*this)._M_next) ;
(&raw mut (*this)._M_trailing_empty).write(false ); } pub unsafe fn constructor_2(this: *mut Self, mut parent_: *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ , current_: ParameterObject<RandomAccessIterator<libc::c_char> >, mut next_: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) { let current_ =  current_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; (&raw mut (*this)._M_parent).write(parent_ ); Constructor::construct( &raw mut (*this)._M_cur , ((current_ ).bind_rvalue(),)) ;
(&raw mut (*this)._M_next).write(next_ .clone() ); (&raw mut (*this)._M_trailing_empty).write(false ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let this =  this.as_ptr() as *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  ; { temporary!(__tmp_48: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_49: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_48, Constructor::construct( &raw mut __tmp_48 , ((& ( * this ) . _M_cur ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_49, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , &raw mut __tmp_49 , ) )) ) ;
__v } } ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator > { let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  ; { temporary!(__tmp_50: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_cur ).bind_lvalue(), (temporary!(__tmp_50, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , &raw mut __tmp_50 , ) )).bind_rvalue()).as_ptr() } ;
if { temporary!(__tmp_51: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());NotEqualComparable::is_not_equal((& mut ( * this ) . _M_cur ).bind_lvalue_const(), (temporary!(__tmp_51, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_51 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) )).bind_lvalue_const()) } { { temporary!(__tmp_52: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_cur ).bind_lvalue(), (temporary!(__tmp_52, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * this ) . _M_next ) , &raw mut __tmp_52 , ) )).bind_rvalue()).as_ptr() } ;
if { temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());Cpp17EqualityComparable::is_equal((& mut ( * this ) . _M_cur ).bind_lvalue_const(), (temporary!(__tmp_53, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_53 , LvalueRef ::bind ( & mut ( * ( * this ) . _M_parent ) . _M_base ) , ) )).bind_lvalue_const()) } { ( * this ) . _M_trailing_empty = true ;
{ temporary!(__tmp_54: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_55: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());( * this ) . _M_next = { let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_54, Constructor::construct( &raw mut __tmp_54 , ((& mut ( * this ) . _M_cur ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_55, Constructor::construct( &raw mut __tmp_55 , ((& mut ( * this ) . _M_cur ).bind_lvalue_const(),)) )) ) ;
__v } } ;
} else { { temporary!(__tmp_56: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());( * this ) . _M_next =   { temporary!(__tmp_56, Constructor::construct( &raw mut __tmp_56 , ((& mut ( * this ) . _M_cur ).bind_lvalue_const(),)) ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::_M_find_next ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) ) , ParameterObject::bind(& mut __tmp_56) , ) }   } ;
} } else { ( * this ) . _M_trailing_empty = false ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  ; let mut tmp_ : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator = ( * this ) .clone() ;
;
;
std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
return tmp_ .clone() ;
} }
impl IteratorTraits for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type DifferenceType = i64 ; type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Sentinel
{
    _M_end: RandomAccessIterator<libc::c_char>,
}
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Sentinel { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char___ > , pub _M_base : std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , _M_pattern : std_ranges_single_view_char_ , _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; if ! ( std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) ) { { temporary!(__tmp_57: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { let _val_: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  =   { let __object = this ; temporary!(__tmp_57, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_57 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::_M_find_next ( LvalueRef::bind(__object) , ParameterObject::bind(& mut __tmp_57) , ) }   ; std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , _val_ , ) }   } ;
} { temporary!(__tmp_58: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  = ZeroInitialization::zero_init(); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_58, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_58 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) , ( * ((std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , ) ).as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ) ) .clone() ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; { { temporary!(__tmp_59: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator  = ZeroInitialization::zero_init(); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_2(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_59, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_59 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) , { let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(&raw mut __v) ;
__v } ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn _M_find_next ( this: LvalueRef<Self> , it_ : ParameterObject<RandomAccessIterator<libc::c_char> > , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let it_ =  it_.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; let mut __decomp_115 : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ = { temporary!(__tmp_61: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_62: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_60: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());  { let __object = &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut search_58)) ; temporary!(__tmp_60, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_60, ParameterObject::bind(temporary!(__tmp_61, Constructor::construct( &raw mut __tmp_61 , ((it_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_62, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_62 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ); let _r2_: *mut std_ranges_single_view_char_  = & mut ( * this ) . _M_pattern ; std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______class_std_ranges_single_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_60 ) , LvalueRef ::bind ( _r2_ ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } ;
;
object!(__b,  RandomAccessIterator<libc::c_char>  , |__b| get_54 ( __b , RvalueRef ::bind ( & mut __decomp_115 ) , ) ); ;
object!(__e,  RandomAccessIterator<libc::c_char>  , |__e| get_55 ( __e , RvalueRef ::bind ( & mut __decomp_115 ) , ) ); ;
;
if { temporary!(__tmp_63: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());( NotEqualComparable::is_not_equal((& mut __b ).bind_lvalue_const(), (temporary!(__tmp_63, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_63 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )).bind_lvalue_const()) ) && ( std_ranges___access__Empty :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_42)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_pattern ) , ) ) } { PrefixIncrement::prefix_increment((& mut __b ).bind_lvalue()).as_ptr() ;
PrefixIncrement::prefix_increment((& mut __e ).bind_lvalue()).as_ptr() ;
} { temporary!(__tmp_64: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_65: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_64, Constructor::construct( &raw mut __tmp_64 , ((& mut __b ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_65, Constructor::construct( &raw mut __tmp_65 , ((& mut __e ).bind_lvalue_const(),)) )) ) ;
__v } } ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >>, ) { let _a0 =  _a0.as_ptr() as *const std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_2(&raw mut (*this)._M_cached_begin, LvalueRef::bind(& ( * _a0 ) . _M_cached_begin )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__  ; (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pattern).write(( * _a0 ) . _M_pattern ); std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub static mut _S_arity_116: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_117: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Split {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Split {
    pub unsafe fn operator_call_1_class_std_basic_string_char__ref_const_char_ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__,
        r_: LvalueRef<Vec<libc::c_char>>,
        f_: LvalueRef<Const<libc::c_char>>,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Split;
        let r_ = r_.as_ptr() as *mut Vec<libc::c_char>;
        let f_ = f_.as_ptr() as *const libc::c_char;
        std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_3_1(__return, LvalueRef::bind(r_ ),   * f_   ) ;
        return;
    }
}
pub static mut split_118: std::cell::LazyCell<std_ranges_views__Split> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Split>::default() });
static mut _S_needs_cached_begin_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (!(true)) && (!((true) && (true))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ > , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ , }
impl std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut r_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        (&raw mut (*this)._M_base).write(r_);
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ >::default() );
    }    pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        {
            temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                temporary!(__tmp_66, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , &raw mut __tmp_66 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) );
                make_reverse_iterator_5(ParameterObject::bind(&mut __tmp_66))
            };
        };
    }    pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this =  this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        {
            temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                temporary!(__tmp_67, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , &raw mut __tmp_67 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) );
                make_reverse_iterator_5(ParameterObject::bind(&mut __tmp_67))
            };
        };
    }
}
static mut _S_needs_cached_begin_120: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (!(true)) && (!((false) && (false))) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub __base : EmptyBase< std_ranges_view_interface_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ > , pub _M_base : std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_ , }
impl std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub unsafe fn constructor_2(this: *mut Self, r_: ParameterObject<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) { let r_ =  r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ; std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(r_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_ >::default() ); } pub unsafe fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { let this =  this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; return make_reverse_iterator_6 ( std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
} pub unsafe fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { let this =  this.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; return make_reverse_iterator_6 ( std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  ; std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(&raw mut (*this)._M_base, RvalueRef::bind(& mut ( * _a0 ) . _M_base )) ;
(&raw mut (*this)._M_cached_begin).write(( * _a0 ) . _M_cached_begin ); } }
pub static mut __is_reversible_subrange_121: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reversible_subrange_122: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_view_123: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_reverse_view_124: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_has_simple_call_op_125: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Reverse {
    pub __base:
        EmptyBase<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Reverse {
    pub unsafe fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.as_ptr() as *const std_ranges_views__Reverse;
        let r_ = r_.as_ptr() as *mut CxxVector<i32>;
        {
            {
                return {
                    let mut __v: std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                    std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges_views__Reverse;
        let r_ =  r_.as_ptr() as *mut std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__  ;
        {
            {
                {
                    temporary!(__tmp_68: std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ = ZeroInitialization::zero_init());
                    std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_2(__return, ParameterObject::bind(temporary!(__tmp_68, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(&raw mut __tmp_68, RvalueRef::bind(r_ )) )) )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut reverse_126: std::cell::LazyCell<std_ranges_views__Reverse> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Reverse>::default() });
pub unsafe fn operator_eq_90(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
) -> bool {
    let x_ =
        x_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
    let y_ =
        y_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_eq_59(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
pub unsafe fn operator_cmp_92(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
) -> libcc2rs::StrongOrdering {
    let x_ =
        x_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
    let y_ =
        y_.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_61(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    _M_current: std_ranges_iota_view_int__int___Iterator,
    _M_end: std_ranges_iota_view_int__int___Iterator,
    _M_n: i64,
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    unsafe fn constructor_1(
        this: *mut Self,
        mut parent_: *const std_ranges_chunk_view_std_ranges_iota_view_int__int__,
        mut current_: std_ranges_iota_view_int__int___Iterator,
        mut missing_: i64,
    ) {
        (&raw mut (*this)._M_current).write(current_);
        (&raw mut (*this)._M_end).write(std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & ( * parent_ ) . _M_base ) , ) );
        (&raw mut (*this)._M_n).write((*parent_)._M_n);
        (&raw mut (*this)._M_missing).write(missing_);
    }
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        this.write(<Self as Default>::default());
    }    pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.as_ptr()
            as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return {
            temporary!(__tmp_69: std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());
            {
                let __object =
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_111));
                temporary!(__tmp_69, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_69, ( * this ) . _M_current , ( * this ) . _M_end ) );
                let _n_: i64 = (*this)._M_n;
                std_ranges_views__Take :: operator_call_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__long ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_69 ) , _n_ , )
            }
        };
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_> {
        let this = this.as_ptr()
            as *mut std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        (*this)._M_missing = {
            let _it_: *mut std_ranges_iota_view_int__int___Iterator = &mut (*this)._M_current;
            let _n_: i64 = (*this)._M_n;
            let _bound_: std_ranges_iota_view_int__int___Iterator = (*this)._M_end;
            std_ranges___advance_fn :: operator_call_3_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_47)) ) , LvalueRef ::bind ( _it_ ) , _n_ , _bound_ , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    fn default() -> Self {
        unsafe {
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
                _M_current: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_end: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_n: 0_i64,
                _M_missing: 0_i64,
            }
        }
    }
}
pub unsafe fn operator_cmp_127(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_;
    let y_ = y_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_;
    return {
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &(*x_)._M_current;
        let _y_: *const std_ranges_iota_view_int__int___Iterator = &(*y_)._M_current;
        operator_cmp_61(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    _M_current: std_ranges_iota_view_int__int___Iterator,
    _M_end: std_ranges_iota_view_int__int___Iterator,
    _M_n: i64,
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl IteratorTraits for std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    fn default() -> Self {
        unsafe {
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
                _M_current: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_end: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_n: 0_i64,
                _M_missing: 0_i64,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    pub __base:
        EmptyBase<std_ranges_view_interface_std_ranges_chunk_view_std_ranges_iota_view_int__int___>,
    _M_base: std_ranges_iota_view_int__int_,
    _M_n: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut base_: std_ranges_iota_view_int__int_,
        mut n_: i64,
    ) {
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_n).write(n_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub unsafe fn begin_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        return {
            let mut __v: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
                ZeroInitialization::zero_init();
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_::constructor_1(&raw mut __v, this , std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) , 0_i64 ) ;
            __v
        };
    }
    pub unsafe fn end_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.as_ptr() as *const std_ranges_chunk_view_std_ranges_iota_view_int__int__;
        {
            let mut missing_ : i64 =   (     ( ( * this ) . _M_n ) - (   ( std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_48)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) % ( ( * this ) . _M_n )   )     ) % ( ( * this ) . _M_n )   ;
            return {
                let mut __v: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ =
                    ZeroInitialization::zero_init();
                std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_::constructor_1(&raw mut __v, this , std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) , missing_ ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut _S_arity_128: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_129: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Chunk {
    pub __base: EmptyBase<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_>,
    __empty: EmptyObject,
}
impl std_ranges_views__Chunk {
    pub unsafe fn operator_call_1_class_std_ranges_iota_view_int__int__long(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        mut n_: i64,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.as_ptr() as *const std_ranges_views__Chunk;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        return {
            let mut __v: std_ranges_chunk_view_std_ranges_iota_view_int__int__ =
                ZeroInitialization::zero_init();
            std_ranges_chunk_view_std_ranges_iota_view_int__int__::constructor_1(
                &raw mut __v,
                *r_,
                n_,
            );
            __v
        };
    }
}
pub static mut chunk_130: std::cell::LazyCell<std_ranges_views__Chunk> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Chunk>::default() });
pub static mut __toable_131: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __toable_132: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __toable_133: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut __toable_134: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub unsafe fn to_135(__return: *mut CxxVector<i32>, r_: RvalueRef<std_ranges_iota_view_int__int_>) {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_70: CxxAllocator<i32> = ZeroInitialization::zero_init());
                        {
                            let _first: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            let _last: std_ranges_iota_view_int__int___Iterator  = std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            temporary!(__tmp_70 = CxxAllocator::zero_init());
                            vector_construct_values_136(
                                __return,
                                _first,
                                _last,
                                LvalueRef::bind(&mut __tmp_70),
                            )
                        }
                    };
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_137(
    __return: *mut CxxVector<i64>,
    r_: RvalueRef<
        std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
) {
    let r_ = r_.as_ptr()
        as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____;
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_71: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
                        temporary!(__tmp_72: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
                        {
                            Constructor::construct(__return, ());
                            let mut __pos = (*(__return)).end();
                            CxxVector::<i64 , CxxAllocator<i64> >::insert_iterators( (__return).bind_lvalue(), ParameterObject::bind(&raw mut __pos), (temporary!(__tmp_71 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r_ ) , ) )).bind_parameter_object(), (temporary!(__tmp_72 = std_ranges___access__End :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( r_ ) , ) )).bind_parameter_object(), );
                        }
                    };
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_138(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    std_set_int__std_less_int___std_allocator_int__::constructor_8_1(__return, std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r_ ) , ) , std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( r_ ) , ) ) ;
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_139(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ;
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_73: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                        {
                            let _first: std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  = std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_39)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            let _last: std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  = std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_40)) ) , LvalueRef ::bind ( r_ ) , ) ;
                            temporary!(__tmp_73 = CxxAllocator::zero_init());
                            vector_construct_values_140(
                                __return,
                                _first,
                                _last,
                                LvalueRef::bind(&mut __tmp_73),
                            )
                        }
                    };
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__InputIter_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___
{
    __empty: EmptyObject,
}
impl IteratorTraits for std_ranges___detail__InputIter_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn to_141(__return: *mut CxxVector<i32>, r_: RvalueRef<std_ranges_iota_view_int__int_>) {
    let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
    {
        {
            {
                to_135(__return, RvalueRef::bind(r_));
                return;
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn to_142(
    __return: *mut std_set_int__std_less_int___std_allocator_int__,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
) {
    let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
    {
        {
            {
                to_138(__return, RvalueRef::bind(r_));
                return;
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__To_std_vector_long__std_allocator_long___ {
    __empty: EmptyObject,
}
impl std_ranges___detail__To_std_vector_long__std_allocator_long___ {
    pub unsafe fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<i64>,
        r_: RvalueRef<
            std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        >,
    ) {
        let this =
            this.as_ptr() as *const std_ranges___detail__To_std_vector_long__std_allocator_long___;
        let r_ =  r_.as_ptr() as *mut std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  ;
        to_137(__return, RvalueRef::bind(r_));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    __empty: EmptyObject,
}
impl std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( this: LvalueRef<Const<Self>> , __return: *mut CxxVector<Vec<libc::c_char>> , r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let this =  this.as_ptr() as *const std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____  ; let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__  ; to_139 ( __return , RvalueRef ::bind ( r_ ) , ) ;
return ;
;
} }pub unsafe fn to_143 ( ) -> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____{
    return {
        let mut __v: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____  = ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____::constructor_1_1(&raw mut __v, 0 ) ;
        __v
    };
}pub unsafe fn to_144 ( ) -> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______{
    return {
        let mut __v: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______  = ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_1_1(&raw mut __v, 0 ) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__To2_std_vector_ {
    __empty: EmptyObject,
}
impl std_ranges___detail__To2_std_vector_ {
    pub unsafe fn operator_call_1_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        __return: *mut CxxVector<i32>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let this = this.as_ptr() as *const std_ranges___detail__To2_std_vector_;
        let r_ = r_.as_ptr() as *mut std_ranges_iota_view_int__int_;
        to_141(__return, RvalueRef::bind(r_));
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__To2_std_set_ {
    __empty: EmptyObject,
}
impl std_ranges___detail__To2_std_set_ {
    pub unsafe fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_set_int__std_less_int___std_allocator_int__,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    ) {
        let this = this.as_ptr() as *const std_ranges___detail__To2_std_set_;
        let r_ =  r_.as_ptr() as *mut std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__  ;
        to_142(__return, RvalueRef::bind(r_));
        return;
    }
}
pub unsafe fn to_145() -> std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__
{
    return {
        let mut __v: std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ =
            ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__::constructor_1_1(
            &raw mut __v,
            0,
        );
        __v
    };
}
pub unsafe fn to_146() -> std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    return {
        let mut __v: std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ =
            ZeroInitialization::zero_init();
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__::constructor_1_1(
            &raw mut __v,
            0,
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_32(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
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
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
pub unsafe fn __cpp2rust_tree_next_147(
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
pub unsafe fn __cpp2rust_tree_previous_148(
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
pub unsafe fn __cpp2rust_tree_replace_149(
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
pub unsafe fn __cpp2rust_tree_rotate_left_150(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_149(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_151(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_149(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_152(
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
                __cpp2rust_tree_rotate_left_150(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_151(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_151(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_150(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_147((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_147((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_eq_153(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) == ((*b).__link_);
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_4_1(this: *mut Self, mut first: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , mut last: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_struct_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false__0 ( LvalueRef::bind(this ) , first , last , ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_33 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_38 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , value: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *mut i32  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_41 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *mut i32  ; { return { temporary!(__tmp_74: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_74, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_38 ( LvalueRef::bind(this ) , &raw mut __tmp_74 , RvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_83_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_32 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_75: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());! (   { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_75 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_eq_153 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_75 ) , ) }   ) } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_148 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_152 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_76: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_76, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_76 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_struct_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false__0 ( this: LvalueRef<Self> , mut first : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , mut last : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! (   { let _x_: *const std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_  = & first ; operator_eq_89 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & last ) , ) }   ) { { { temporary!(__tmp_77: i32 = ZeroInitialization::zero_init());  { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; temporary!(__tmp_77 = std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_41 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( & mut __tmp_77 ) , ) }   } ;
} std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
} } unsafe fn __new_79_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_30 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_79_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_31 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_37 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_35 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_8_1(
        this: *mut Self,
        mut __a0: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_,
        mut __a1: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_,
    ) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_4_1(&raw mut (*this).__base, __a0 , __a1 ) ;
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_79: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_80: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_78: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_81: std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_78 = {
                    temporary!(__tmp_79 = 0);
                    temporary!(__tmp_80 = 5);
                    std_ranges_views__Iota::operator_call_2_int_int(
                        LvalueRef::bind(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iota_64)),
                        ),
                        RvalueRef::bind(&mut __tmp_79),
                        RvalueRef::bind(&mut __tmp_80),
                    )
                }
            );
            temporary!(__tmp_81 = to_145());
            operator_bitor_71(
                v,
                RvalueRef::bind(&mut __tmp_78),
                RvalueRef::bind(&mut __tmp_81),
            )
        }
    });
    object!(wide, CxxVector<i64>, |wide| {
        temporary!(__tmp_82: std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_83: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_82 = {
                    let _r_: *mut CxxVector<i32> = &mut v;
                    operator_bitor_72(
                        LvalueRef::bind(_r_),
                        LvalueRef::bind(
                            &(*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_126)),
                        ),
                    )
                }
            );
            temporary!(__tmp_83 = to_143());
            operator_bitor_73(
                wide,
                RvalueRef::bind(&mut __tmp_82),
                RvalueRef::bind(&mut __tmp_83),
            )
        }
    });
    libc::printf(
        c"%zu %d %ld\n".as_ptr() as *const libc::c_char,
        (v).size(),
        *(v).element(4_usize),
        *(wide).element(0_usize),
    );
    object!(
        sums,
        std_set_int__std_less_int___std_allocator_int__,
        |sums| {
            temporary!(__tmp_87: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_86: std_ranges_iota_view_int__int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_90: i32 = ZeroInitialization::zero_init());
            temporary!(__tmp_89: std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ = ZeroInitialization::zero_init());
            temporary!(__tmp_85: std_ranges_chunk_view_std_ranges_iota_view_int__int__ = ZeroInitialization::zero_init());
            temporary!(__tmp_92: FnPtr<Generic> = ZeroInitialization::zero_init());
            temporary!(__tmp_91: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ = ZeroInitialization::zero_init());
            temporary!(__tmp_84: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ = ZeroInitialization::zero_init());
            temporary!(__tmp_93: std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_84 = {
                        temporary!(
                            __tmp_85 = {
                                temporary!(
                                    __tmp_86 = {
                                        temporary!(__tmp_87 = 0);
                                        temporary!(__tmp_88 = 7);
                                        std_ranges_views__Iota::operator_call_2_int_int(
                                            LvalueRef::bind(
                                                &raw const (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut iota_64,
                                                )),
                                            ),
                                            RvalueRef::bind(&mut __tmp_87),
                                            RvalueRef::bind(&mut __tmp_88),
                                        )
                                    }
                                );
                                temporary!(
                                    __tmp_89 = {
                                        temporary!(__tmp_90 = 3);
                                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut chunk_130)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ >()) ) , RvalueRef ::bind ( & mut __tmp_90 ) , )
                                    }
                                );
                                operator_bitor_74(
                                    RvalueRef::bind(&mut __tmp_86),
                                    RvalueRef::bind(&mut __tmp_89),
                                )
                            }
                        );
                        temporary!(
                            __tmp_91 = {
                                temporary!(__tmp_92 = lambda! ( Generic , { } , | mut part : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , | -> i32 { let mut sum : i32 = 0 ;
;
;
{ ;
let mut __begin0 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const part ) , ) ;
;
;
let mut __end0 : std_ranges_iota_view_int__int___Iterator = std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const part ) , ) ;
;
;
'loop_: while ! (   { let _x_: *const std_ranges_iota_view_int__int___Iterator  = & __begin0 ; operator_eq_59 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( & __end0 ) , ) }   ) { 'for_body: { let mut x : i32 = std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin0 ) , ) ;
;
;
sum += x ;
} std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin0 ) , ) ;
} } return sum ;
} ) );
                                std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_20_32_ ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_100)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ) , RvalueRef ::bind ( & mut __tmp_92 ) , )
                            }
                        );
                        operator_bitor_75(
                            RvalueRef::bind(&mut __tmp_85),
                            RvalueRef::bind(&mut __tmp_91),
                        )
                    }
                );
                temporary!(__tmp_93 = to_146());
                operator_bitor_76(
                    sums,
                    RvalueRef::bind(&mut __tmp_84),
                    RvalueRef::bind(&mut __tmp_93),
                )
            }
        }
    );
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut sums . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut sums . __base ) , ) ;
        'loop_: while !({
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &__begin1;
            operator_eq_153(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = *((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32);
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"b,a,b".as_ptr(),
        (0..)
            .take_while(|&i| *(c"b,a,b".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    object!(words, CxxVector<Vec<libc::c_char>>, |words| {
        temporary!(__tmp_97: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_96: std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ = ZeroInitialization::zero_init());
        temporary!(__tmp_95: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_99: FnPtr<Generic> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ = ZeroInitialization::zero_init());
        temporary!(__tmp_94: std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ = ZeroInitialization::zero_init());
        temporary!(__tmp_103: std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_94, {
                temporary!(__tmp_95, {
                    let _r_: *mut Vec<libc::c_char> = &mut text;
                    temporary!(
                        __tmp_96 = {
                            temporary!(__tmp_97 = ',' as libc::c_char);
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_char ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut split_118)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ >()) ) , RvalueRef ::bind ( & mut __tmp_97 ) , )
                        }
                    );
                    operator_bitor_77(
                        &raw mut __tmp_95,
                        LvalueRef::bind(_r_),
                        RvalueRef::bind(&mut __tmp_96),
                    )
                });
                temporary!(
                    __tmp_98 = {
                        let __object = &raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut transform_100)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ >()) ;
                        temporary!(__tmp_99 = lambda! ( Generic , { } , | __return: *mut Vec<libc::c_char> , mut word : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , | { { temporary!(__tmp_100: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_101: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_102: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_100, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const word ) , &raw mut __tmp_100 , ) ); temporary!(__tmp_101, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const word ) , &raw mut __tmp_101 , ) ); temporary!(__tmp_102 = CxxAllocator::zero_init() ); basic_string_construct_60 ( __return , ParameterObject::bind(& mut __tmp_100) , ParameterObject::bind(& mut __tmp_101) , LvalueRef ::bind ( & mut __tmp_102 ) , ) }   } ;
return ;
;
} ) );
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_32_60_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( & mut __tmp_99 ) , )
                    }
                );
                operator_bitor_78(
                    &raw mut __tmp_94,
                    RvalueRef::bind(&mut __tmp_95),
                    RvalueRef::bind(&mut __tmp_98),
                )
            });
            temporary!(__tmp_103 = to_144());
            operator_bitor_79(
                words,
                RvalueRef::bind(&mut __tmp_94),
                RvalueRef::bind(&mut __tmp_103),
            )
        }
    });
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        (words).size(),
        (*(words).element(1_usize)).as_ptr(),
    );
    object!(odd,  std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  , |odd| { temporary!(__tmp_106: FnPtr<fn(i32 ,) -> bool > = ZeroInitialization::zero_init());temporary!(__tmp_105: std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ = ZeroInitialization::zero_init());temporary!(__tmp_104: std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ = ZeroInitialization::zero_init());  { temporary!(__tmp_104,   { let _r_: *mut CxxVector<i32>  = & mut v ; temporary!(__tmp_105 =   { temporary!(__tmp_106 = FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { unsafe { return   (   ( x ) % ( 2 )   ) != ( 0 )   ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_39_25_ ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut filter_88)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ >()) ) , RvalueRef ::bind ( & mut __tmp_106 ) , ) }   ); operator_bitor_80 ( &raw mut __tmp_104 , LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_105 ) , ) }   ); operator_bitor_81 ( odd , RvalueRef ::bind ( & mut __tmp_104 ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut reverse_126)) ) , ) }    });
    const _: () = assert!(!(false), "!std::ranges::sized_range<decltype(odd)>");;
    const _: () = assert!(
        true,
        "std::sized_sentinel_for<std::reverse_iterator<int *>,\n                                        std::reverse_iterator<const int *>>"
    );;
    {
        temporary!(__tmp_109: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_108: std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_107: std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ = temporary!(__tmp_107,   { let _r_: *mut std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  = & mut odd ; temporary!(__tmp_108 =   { temporary!(__tmp_109 = 5 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_111)) . __base ).cast_mut().cast::<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ >()) ) , RvalueRef ::bind ( & mut __tmp_109 ) , ) }   ); operator_bitor_82 ( &raw mut __tmp_107 , LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_108 ) , ) }   ) ;
        let mut __begin1 : std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ = std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::begin_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ = std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::end_7 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _y_: *const std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__  = & __begin1 ;
            operator_eq_101(LvalueRef::bind(_y_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 =   * ((std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ :: operator_deref_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ).as_ptr() as *mut i32 )   ;
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
            }
            std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ :: operator_inc_11 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_110: std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        temporary!(__tmp_113: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_112: std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        libc::printf(c"%td\n".as_ptr() as *const libc::c_char, {
            temporary!(
                __tmp_110 = {
                    temporary!(__tmp_111 = (v).end());
                    make_move_iterator_8(ParameterObject::bind(&mut __tmp_111))
                }
            );
            temporary!(
                __tmp_112 = {
                    temporary!(__tmp_113 = (v).begin());
                    make_move_iterator_8(ParameterObject::bind(&mut __tmp_113))
                }
            );
            operator_sub_7(
                LvalueRef::bind(&mut __tmp_110),
                LvalueRef::bind(&mut __tmp_112),
            )
        })
    };
    0
}
pub unsafe fn ref_85(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> *mut FnPtr<fn(i32) -> bool> {
    let object = object.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn reference_wrapper_operator_Call_19(
    wrapper: LvalueRef<Const<*mut FnPtr<fn(i32) -> bool>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = wrapper.as_ptr() as *const *mut FnPtr<fn(i32) -> bool>;
    let args = args.as_ptr() as *mut i32;
    return __invoke_20(LvalueRef::bind(*wrapper), LvalueRef::bind(args));
}
pub unsafe fn basic_string_construct_60(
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
                let mut __tmp_114 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_114);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn vector_reserve_range_154(
    _a0: LvalueRef<CxxVector<i32>>,
    _a1: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    _a2: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    mut _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_ptr() as *mut CxxVector<i32>;
    let _a1 = _a1.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
    let _a2 = _a2.as_ptr() as *const std_ranges_iota_view_int__int___Iterator;
}
pub unsafe fn vector_reserve_range_155(
    _a0: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    _a1: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    _a2: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    mut _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let _a1 =  _a1.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ;
    let _a2 =  _a2.as_ptr() as *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  ;
}
pub unsafe fn vector_construct_values_136(
    __return: *mut CxxVector<i32>,
    mut first: std_ranges_iota_view_int__int___Iterator,
    mut last: std_ranges_iota_view_int__int___Iterator,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    object!(result, CxxVector<i32>, |result| Constructor::construct(
        result,
        ((allocator).bind_lvalue_const(),)
    ));
    vector_reserve_range_154(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while !({
        let _x_: *const std_ranges_iota_view_int__int___Iterator = &first;
        operator_eq_59(LvalueRef::bind(_x_), LvalueRef::bind(&last))
    }) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                std_ranges_iota_view_int__int___Iterator::operator_deref(LvalueRef::bind(
                    &raw const first,
                )),
            );
        }
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(&raw mut first));
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn vector_construct_values_140(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    mut first : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_,
    mut last : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    object!(result, CxxVector<Vec<libc::c_char>>, |result| {
        Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    });
    vector_reserve_range_155(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while !({
        let _x_: *const std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_  = & first ;
        operator_eq_95(LvalueRef::bind(_x_), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                temporary!(__tmp_115: Vec<libc::c_char> = ZeroInitialization::zero_init());
                &mut *CxxVector::emplace_back((& mut result ).bind_lvalue(), (<RvalueRef<Vec<libc::c_char> >>::bind(temporary!(__tmp_115, std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const first ) , &raw mut __tmp_115 , ) ) ),))
            };
        }
        std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
impl Swappable for std_ranges_iota_view_int__int___Iterator {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_ranges_iota_view_int__int___Iterator {
    type IndirectionResult = i32;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_ranges_iota_view_int__int___Iterator {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type IndirectionResult = LvalueRef<i32 >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<i32 > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut i32 ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type IndirectionResult = Vec<libc::c_char> ; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> Vec<libc::c_char> { let a =  a.as_ptr() as *const Self  ; { let mut __v: Vec<libc::c_char>  = ZeroInitialization::zero_init(); Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __v , ) ;
__v } } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_ranges_iota_view_int__int___Iterator {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_ranges_iota_view_int__int___Iterator
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _x_: *const Self = a;
            operator_eq_59(LvalueRef::bind(_x_), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_ranges_iota_view_int__int___Iterator
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(
            !({
                let _x_: *const Self = a;
                operator_eq_59(LvalueRef::bind(_x_), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( ! (   { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _x_: *const Self  = a ; operator_eq_95 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write ( ! (   { let _x_: *const Self  = a ; operator_eq_95 ( LvalueRef ::bind ( _x_ ) , LvalueRef ::bind ( b ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Swappable for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type IndirectionResult = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let a =  a.as_ptr() as *const Self  ; Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_6 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_sentinel_0);
    std::cell::LazyCell::force(&*&raw const begin_39);
    std::cell::LazyCell::force(&*&raw const end_40);
    std::cell::LazyCell::force(&*&raw const size_41);
    std::cell::LazyCell::force(&*&raw const empty_42);
    std::cell::LazyCell::force(&*&raw const data_43);
    std::cell::LazyCell::force(&*&raw const cbegin_44);
    std::cell::LazyCell::force(&*&raw const cend_45);
    std::cell::LazyCell::force(&*&raw const advance_47);
    std::cell::LazyCell::force(&*&raw const distance_48);
    std::cell::LazyCell::force(&*&raw const prev_49);
    std::cell::LazyCell::force(&*&raw const __is_span_50);
    std::cell::LazyCell::force(&*&raw const __is_span_51);
    std::cell::LazyCell::force(&*&raw const _S_store_size_52);
    std::cell::LazyCell::force(&*&raw const _S_store_size_53);
    std::cell::LazyCell::force(&*&raw const __is_subrange_56);
    std::cell::LazyCell::force(&*&raw const find_if_57);
    std::cell::LazyCell::force(&*&raw const search_58);
    std::cell::LazyCell::force(&*&raw const single_63);
    std::cell::LazyCell::force(&*&raw const iota_64);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_83);
    std::cell::LazyCell::force(&*&raw const all_84);
    std::cell::LazyCell::force(&*&raw const _S_arity_86);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_87);
    std::cell::LazyCell::force(&*&raw const filter_88);
    std::cell::LazyCell::force(&*&raw const _S_arity_98);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_99);
    std::cell::LazyCell::force(&*&raw const transform_100);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_102);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_103);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_104);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_105);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_106);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_107);
    std::cell::LazyCell::force(&*&raw const __is_repeat_view_108);
    std::cell::LazyCell::force(&*&raw const _S_arity_109);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_110);
    std::cell::LazyCell::force(&*&raw const take_111);
    std::cell::LazyCell::force(&*&raw const _S_arity_112);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_113);
    std::cell::LazyCell::force(&*&raw const _S_arity_116);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_117);
    std::cell::LazyCell::force(&*&raw const split_118);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_119);
    std::cell::LazyCell::force(&*&raw const _S_needs_cached_begin_120);
    std::cell::LazyCell::force(&*&raw const __is_reversible_subrange_121);
    std::cell::LazyCell::force(&*&raw const __is_reversible_subrange_122);
    std::cell::LazyCell::force(&*&raw const __is_reverse_view_123);
    std::cell::LazyCell::force(&*&raw const __is_reverse_view_124);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_125);
    std::cell::LazyCell::force(&*&raw const reverse_126);
    std::cell::LazyCell::force(&*&raw const _S_arity_128);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_129);
    std::cell::LazyCell::force(&*&raw const chunk_130);
    std::cell::LazyCell::force(&*&raw const __toable_131);
    std::cell::LazyCell::force(&*&raw const __toable_132);
    std::cell::LazyCell::force(&*&raw const __toable_133);
    std::cell::LazyCell::force(&*&raw const __toable_134);
}
