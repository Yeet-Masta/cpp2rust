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
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    container_: *mut CxxVector<Vec<libc::c_char>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) { let container =  container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; CxxVector::push_back((( * this ) . container_ ).bind_lvalue(), (value ).bind_rvalue()) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub unsafe fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<libc::c_char>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____
{
    base_: RandomAccessIterator<Vec<libc::c_char>>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Vec<libc::c_char>> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_rvalue(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return RvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . base_ ).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
} pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> RvalueRef<Vec<libc::c_char> > { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return RvalueRef ::bind ( & mut ( * Subscripting::subscripting((& ( * this ) . base_ ).bind_lvalue_const(), (&(n )).bind_lvalue_const()).as_ptr() ) ) ;
} pub unsafe fn operator_arrow ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; let mut old : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = ( * this ) .clone() ;
;
;
PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return old .clone() ;
} pub unsafe fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; PrefixDecrement::prefix_decrement((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; { temporary!(__tmp_0: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());return { let mut __v: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = ZeroInitialization::zero_init(); std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_0, Addition::addition( &raw mut __tmp_0 , (& ( * this ) . base_ ).bind_lvalue_const(), (&(n )).bind_lvalue_const()) )) ) ;
__v } } ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; AdditionAssignment::addition_assignment((& mut ( * this ) . base_ ).bind_lvalue(), (&(n )).bind_lvalue_const()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type DifferenceType = isize ; type ValueType = Vec<libc::c_char> ; type Pointer = RandomAccessIterator<Vec<libc::c_char>> ; type Reference = RvalueRef<Vec<libc::c_char> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______
{
    base_: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> >, ) { let base =  base.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>  ; Constructor::construct( &raw mut (*this).base_ , ((base ).bind_rvalue(),)) ;
} pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> , ) { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this =  this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; return RvalueRef ::bind ( & mut ( * ((Indirection::indirection((& ( * this ) . base_ ).bind_lvalue_const())).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) ;
} pub unsafe fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { let this =  this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ; let mut old : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ = ( * this ) .clone() ;
;
;
PrefixIncrement::prefix_increment((& mut ( * this ) . base_ ).bind_lvalue()).as_ptr() ;
return old .clone() ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> ; type Reference = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this =  this.as_ptr() as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__  ;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<Vec<libc::c_char>> {
        let this =  this.as_ptr() as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__  ;
        return RvalueRef::bind(
            &mut (*((std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
                LvalueRef::bind(&raw const (*this).base_),
            ))
            .as_ptr() as *mut Vec<libc::c_char>)),
        );
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>
    {
        let this = this.as_ptr()
            as *mut std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut (*this).base_),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
        let this = this.as_ptr()
            as *mut std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
        let mut old : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ =   * this   ;
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(&raw mut (*this).base_),
        );
        return old;
    }
    pub unsafe fn operator_dec_11(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>
    {
        let this = this.as_ptr()
            as *mut std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_dec_8(
            LvalueRef::bind(&raw mut (*this).base_),
        );
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = std___cpp2rust_list_iterator_std_basic_string_char___false_;
    type Reference = RvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    return {
        temporary!(__tmp_1: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_1, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const(), (temporary!(__tmp_2, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    return {
        temporary!(__tmp_3: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_3, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const(), (temporary!(__tmp_4, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_4 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
    b: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
    let b = b.as_ptr()
        as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
    return {
        temporary!(__tmp_5: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_5 = std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_6 = std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_4(LvalueRef::bind(&mut __tmp_5), LvalueRef::bind(&mut __tmp_6))
        }
    };
}
pub unsafe fn operator_ne_5(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    return {
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_7, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) )).bind_lvalue_const(), (temporary!(__tmp_8, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_8 , ) )).bind_lvalue_const())   )
    };
}
pub unsafe fn operator_ne_6(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    return {
        temporary!(__tmp_9: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        ! (   Cpp17EqualityComparable::is_equal((temporary!(__tmp_9, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_9 , ) )).bind_lvalue_const(), (temporary!(__tmp_10, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_10 , ) )).bind_lvalue_const())   )
    };
}
pub unsafe fn operator_ne_7(
    a: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
    b: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
    let b = b.as_ptr()
        as *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__;
    return {
        temporary!(__tmp_11: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_12: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
        !({
            temporary!(__tmp_11 = std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_12 = std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_eq_4(
                LvalueRef::bind(&mut __tmp_11),
                LvalueRef::bind(&mut __tmp_12),
            )
        })
    };
}
pub unsafe fn operator_lt_8(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    return {
        temporary!(__tmp_13: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        LessThanComparable::is_less((temporary!(__tmp_13, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_13 , ) )).bind_lvalue_const(), (temporary!(__tmp_14, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_14 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_9(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    return {
        temporary!(__tmp_16: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_16, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_16 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>>  ,  temporary!(__tmp_18, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_18 , ) ) as *const RandomAccessIterator<Vec<libc::c_char>>  ,) { (__tmp_15, __tmp_17,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_15 ).bind_lvalue_const(), (__tmp_17 ).bind_lvalue_const()); __r} } }
    };
}
pub unsafe fn operator_sub_10(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    let b =  b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  ;
    return {
        temporary!(__tmp_20: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_20, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_20 , ) ) as *const RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>  ,  temporary!(__tmp_22, std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_22 , ) ) as *const RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>  ,) { (__tmp_19, __tmp_21,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_19 ).bind_lvalue_const(), (__tmp_21 ).bind_lvalue_const()); __r} } }
    };
}pub unsafe fn make_move_iterator_11 ( it : ParameterObject<RandomAccessIterator<Vec<libc::c_char>> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____{
    let it = it.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    {
        temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = ZeroInitialization::zero_init();
            std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_23, Constructor::construct( &raw mut __tmp_23 , ((it ).bind_rvalue(),)) )) ) ;
            __v
        };
    };
}pub unsafe fn make_move_iterator_12 ( it : ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______{
    let it = it.as_ptr() as *mut RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>;
    {
        temporary!(__tmp_24: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______  = ZeroInitialization::zero_init();
            std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_24, Constructor::construct( &raw mut __tmp_24 , ((it ).bind_rvalue(),)) )) ) ;
            __v
        };
    };
}
pub unsafe fn make_move_iterator_13(
    mut it: std___cpp2rust_list_iterator_std_basic_string_char___false_,
) -> std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    return {
        let mut __v: std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__  = ZeroInitialization::zero_init();
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::constructor_2(&raw mut __v, it ) ;
        __v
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
pub unsafe fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_list_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut std___cpp2rust_list_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_list_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_list_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this =
            this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___false_;
        let mut old: std___cpp2rust_list_iterator_std_basic_string_char___false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other =
            other.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_std_basic_string_char___false_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<Vec<libc::c_char>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<Vec<libc::c_char>>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
        {
            temporary!(__tmp_25: std___cpp2rust_list_iterator_std_basic_string_char___false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_std_basic_string_char___true_ = {
                    let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_25 = std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this ) , ) ) )) ;
                    __v
                };
                let _first: *const Vec<libc::c_char> = (*values).begin();
                let _last: *const Vec<libc::c_char> = (*values).end();
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).next,
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_list_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                derived_ptr!(
                    link,
                    std___cpp2rust_list_node_std_basic_string_char__,
                    __base
                ) as *mut std___cpp2rust_list_node_std_basic_string_char__,
            );
            link = next;
        }
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
            LvalueRef::bind(this),
        );
    }
    unsafe fn __delete(
        this: LvalueRef<Self>,
        mut node: *mut std___cpp2rust_list_node_std_basic_string_char__,
    ) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_15(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                link,
            );
            __v
        };
    }
    pub unsafe fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: *const Vec<libc::c_char>,
        mut last: *const Vec<libc::c_char>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link  =  base_ptr!(std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * first ) ) , ) , __base) as *mut std___cpp2rust_list_link   ;
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> *mut std___cpp2rust_list_node_std_basic_string_char__ {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        return __cpp2rust_new_node_14(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_list_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_17(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_18(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: LvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
pub unsafe fn construct_and_compare_19() {
    object!(a, CxxVector<Vec<libc::c_char>>, |a| {
        temporary!(__tmp_26: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            a,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_26 = [
                        std::slice::from_raw_parts(
                            c"x".as_ptr(),
                            (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"yy".as_ptr(),
                            (0..).take_while(|&i| *(c"yy".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"zzz".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"zzz".as_ptr()).add(i) != 0)
                                .count()
                                + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    object!(it,  std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  , |it| { temporary!(__tmp_27: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(it, ParameterObject::bind(temporary!(__tmp_27 = (a ).begin() )) )  });
    let mut s : Vec<libc::c_char> = std::mem::replace( &mut ( * ((std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  , vec![0]) ;
    let _dtor_s = DestroyGuard::new(&raw mut s);
    std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_inc_9 ( LvalueRef::bind(&raw mut it ) , ) ;
    object!(b, CxxVector<Vec<libc::c_char>>, |b| {
        temporary!(__tmp_30: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = ZeroInitialization::zero_init());
        {
            Constructor::construct(b, ());
            let mut __pos = (*(b)).end();
            CxxVector::<Vec<libc::c_char>, CxxAllocator<Vec<libc::c_char>>>::insert_iterators(
                (b).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_28 = {
                        temporary!(
                            __tmp_29,
                            Addition::addition(
                                &raw mut __tmp_29,
                                (temporary!(__tmp_30 = (a).begin())).bind_lvalue_const(),
                                (&(1_isize)).bind_lvalue_const()
                            )
                        );
                        make_move_iterator_11(ParameterObject::bind(&mut __tmp_29))
                    }
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_31 = {
                        temporary!(__tmp_32 = (a).end());
                        make_move_iterator_11(ParameterObject::bind(&mut __tmp_32))
                    }
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_41: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match (match (match (match (match (match ({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_38,) => {
                    (*__tmp_38).put(((b).size()) as u64);
                    &raw mut (*__tmp_38)
                }
            } as *mut Stream,)
            {
                (__tmp_37,) => {
                    (*__tmp_37).put_str(&string_bytes(&(*(b).element(1_usize))));
                    &raw mut (*__tmp_37)
                }
            } as *mut Stream,)
            {
                (__tmp_36,) => {
                    (*__tmp_36).put((*(a).element(0_usize)).len() <= 1);
                    &raw mut (*__tmp_36)
                }
            } as *mut Stream,)
            {
                (__tmp_35,) => {
                    (*__tmp_35).put(((*(a).element(2_usize)).len() - 1) as u64);
                    &raw mut (*__tmp_35)
                }
            } as *mut Stream,)
            {
                (__tmp_34,) => {
                    (  * __tmp_34   ).put(     { let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = & it ; temporary!(__tmp_39 =   { temporary!(__tmp_40, Addition::addition( &raw mut __tmp_40 , (temporary!(__tmp_41 = (a ).begin() )).bind_lvalue_const(), (&(1_isize )).bind_lvalue_const()) ); make_move_iterator_11 ( ParameterObject::bind(& mut __tmp_40) , ) }   ); operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_39 ) , ) }      );
                    &raw mut (*__tmp_34)
                }
            } as *mut Stream,)
            {
                (__tmp_33,) => {
                    (  * __tmp_33   ).put(   (  (  * ( Indirection::indirection((temporary!(__tmp_42, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(&raw const it ) , &raw mut __tmp_42 , ) )).bind_lvalue_const()).as_ptr() ) .cast_const()   ).len() - 1  ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    construct_and_compare_19();
    object!(
        v,
        CxxVector<std_unique_ptr_int__std_default_delete_int__>,
        |v| Constructor::construct(v, ())
    );
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                {
                    temporary!(__tmp_43: std_unique_ptr_int__std_default_delete_int__ = ZeroInitialization::zero_init());
                    CxxVector::push_back(
                        (&mut v).bind_lvalue(),
                        (temporary!(
                            __tmp_43,
                            make_unique_18(&raw mut __tmp_43, LvalueRef::bind(&mut i),)
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            i.postfix_inc();
        }
    }
    object!(
        w,
        CxxVector<std_unique_ptr_int__std_default_delete_int__>,
        |w| {
            temporary!(__tmp_45: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
            temporary!(__tmp_44: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ = ZeroInitialization::zero_init());
            temporary!(__tmp_47: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> = ZeroInitialization::zero_init());
            temporary!(__tmp_46: std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ = ZeroInitialization::zero_init());
            {
                Constructor::construct(w, ());
                let mut __pos = (*(w)).end();
                CxxVector::<
                    std_unique_ptr_int__std_default_delete_int__,
                    CxxAllocator<std_unique_ptr_int__std_default_delete_int__>,
                >::insert_iterators(
                    (w).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(
                        __tmp_44 = {
                            temporary!(__tmp_45 = (v).begin());
                            make_move_iterator_12(ParameterObject::bind(&mut __tmp_45))
                        }
                    ))
                    .bind_parameter_object(),
                    (temporary!(
                        __tmp_46 = {
                            temporary!(__tmp_47 = (v).end());
                            make_move_iterator_12(ParameterObject::bind(&mut __tmp_47))
                        }
                    ))
                    .bind_parameter_object(),
                );
            }
        }
    );
    {
        match (match ({
            (*libcc2rs::cout_unsafe()).put(((w).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_49,) => {
                (*__tmp_49).put(
                    *((std_unique_ptr_int__std_default_delete_int__::operator_deref(
                        LvalueRef::bind(&raw const (*(w).element(3_usize))),
                    ))
                    .as_ptr() as *mut i32),
                );
                &raw mut (*__tmp_49)
            }
        } as *mut Stream,)
        {
            (__tmp_48,) => {
                (*__tmp_48).put({
                    let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                        &(*(v).element(0_usize));
                    operator_eq_17(LvalueRef::bind(_p), std::ptr::null_mut())
                });
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        l,
        std_list_std_basic_string_char___std_allocator_std_basic_string_char___,
        |l| {
            temporary!(__tmp_51: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
            temporary!(__tmp_50: CxxInitializerList<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            temporary!(__tmp_52: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_6(
                l,
                ParameterObject::bind(temporary!(
                    __tmp_50 = CxxInitializerList::new(
                        temporary!(
                            __tmp_51 = [
                                std::slice::from_raw_parts(
                                    c"aa".as_ptr(),
                                    (0..).take_while(|&i| *(c"aa".as_ptr()).add(i) != 0).count()
                                        + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"bb".as_ptr(),
                                    (0..).take_while(|&i| *(c"bb".as_ptr()).add(i) != 0).count()
                                        + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"cc".as_ptr(),
                                    (0..).take_while(|&i| *(c"cc".as_ptr()).add(i) != 0).count()
                                        + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        3
                    )
                )),
                LvalueRef::bind(temporary!(__tmp_52 = CxxAllocator::zero_init())),
            )
        }
    );
    object!(d, CxxVector<Vec<libc::c_char>>, |d| Constructor::construct(
        d,
        ()
    ));
    CxxVector::reserve((&mut d).bind_lvalue(), 5_usize);
    {
        temporary!(__tmp_53: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::insert_iterators(
            (&mut d).bind_lvalue(),
            (temporary!(
                __tmp_53,
                Constructor::construct(
                    &raw mut __tmp_53,
                    ((&mut ((d).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (&mut (make_move_iterator_13(
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                    LvalueRef::bind(&raw mut l),
                ),
            )))
                .bind_parameter_object(),
            (&mut (make_move_iterator_13(
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                    LvalueRef::bind(&raw mut l),
                ),
            )))
                .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_54: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::assign_iterators(
            (&mut d).bind_lvalue(),
            (&mut ({
                temporary!(__tmp_54 = (d).begin());
                make_move_iterator_11(ParameterObject::bind(&mut __tmp_54))
            }))
                .bind_parameter_object(),
            (&mut ({
                temporary!(__tmp_55 = (d).begin());
                make_move_iterator_11(ParameterObject::bind(&mut __tmp_55))
            }))
                .bind_parameter_object(),
        )
    };
    {
        let _first: std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ =
            make_move_iterator_13(
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                    LvalueRef::bind(&raw mut l),
                ),
            );
        let _last: std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ =
            make_move_iterator_13(
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                    LvalueRef::bind(&raw mut l),
                ),
            );
        copy_20(_first, _last, back_inserter_0(LvalueRef::bind(&mut d)))
    };
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(((d).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_56,) => {
                (  * __tmp_56   ).put( (  * ((std_list_std_basic_string_char___std_allocator_std_basic_string_char___::front_36 ( LvalueRef::bind(&raw mut l ) , ) ).as_ptr() as *mut Vec<libc::c_char> )   ).len() <= 1  );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(s, CxxVector<Vec<libc::c_char>>, |s| {
        temporary!(__tmp_57: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            s,
            ((&mut (CxxInitializerList::new(
                temporary!(
                    __tmp_57 = [
                        std::slice::from_raw_parts(
                            c"p".as_ptr(),
                            (0..).take_while(|&i| *(c"p".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"q".as_ptr(),
                            (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            c"r".as_ptr(),
                            (0..).take_while(|&i| *(c"r".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>,
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    let mut b : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = { temporary!(__tmp_58: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { temporary!(__tmp_58 = (s ).begin() ); make_move_iterator_11 ( ParameterObject::bind(& mut __tmp_58) , ) }   } ;
    let mut e : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = { temporary!(__tmp_59: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());  { temporary!(__tmp_59 = (s ).end() ); make_move_iterator_11 ( ParameterObject::bind(& mut __tmp_59) , ) }   } ;
    {
        temporary!(__tmp_65: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_67: std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            match (match (match (match ({
                let mut __tmp_64 = {
                    ({
                        let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = & e ;
                        operator_sub_9(LvalueRef::bind(_a), LvalueRef::bind(&b))
                    }) as i64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_64);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_63,) => {
                    (  * __tmp_63   ).put(     { let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = & b ; operator_lt_8 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & e ) , ) }      );
                    &raw mut (*__tmp_63)
                }
            } as *mut Stream,)
            {
                (__tmp_62,) => {
                    (  * __tmp_62   ).put(     { let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = & b ; operator_ne_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & e ) , ) }      );
                    &raw mut (*__tmp_62)
                }
            } as *mut Stream,)
            {
                (__tmp_61,) => {
                    (  * __tmp_61   ).put(   (  (  * ( Indirection::indirection((temporary!(__tmp_65, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(&raw const b ) , &raw mut __tmp_65 , ) )).bind_lvalue_const()).as_ptr() ) .cast_const()   ).len() - 1  ) as u64    );
                    &raw mut (*__tmp_61)
                }
            } as *mut Stream,)
            {
                (__tmp_60,) => {
                    (  * __tmp_60   ).put(   (  (  * ( Indirection::indirection((temporary!(__tmp_66, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_67 =   std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_add ( LvalueRef::bind(&raw const b ) , 1_isize , )   ) ) ) ) , &raw mut __tmp_66 , ) )).bind_lvalue_const()).as_ptr() ) .cast_const()   ).len() - 1  ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    object!(t, Vec<libc::c_char>, |t| {
        temporary!(__tmp_68: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_68 = std::slice::from_raw_parts(
                    c"=".as_ptr(),
                    (0..).take_while(|&i| *(c"=".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            accumulate_21(
                t,
                b.clone(),
                e.clone(),
                ParameterObject::bind(&mut __tmp_68),
                FnPtr::<
                    fn(
                        *mut Vec<libc::c_char>,
                        ParameterObject<Vec<libc::c_char>>,
                        RvalueRef<Vec<libc::c_char>>,
                    ),
                >::new(
                    |__return: *mut Vec<libc::c_char>,
                     a: ParameterObject<Vec<libc::c_char>>,
                     x: RvalueRef<Vec<libc::c_char>>| {
                        unsafe {
                            let a = a.as_ptr() as *mut Vec<libc::c_char>;
                            let x = x.as_ptr() as *mut Vec<libc::c_char>;
                            __return.write({
                                let mut __s = (*a).clone();
                                __s.append_chars((*x).chars());
                                __s
                            });
                            return;
                        }
                    },
                ),
            )
        }
    });
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&t));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut u : Vec<libc::c_char> = std::mem::replace( &mut ( * ((std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const b ) , 2_isize , ) ).as_ptr() as *mut Vec<libc::c_char> ) )  , vec![0]) ;
    let _dtor_u = DestroyGuard::new(&raw mut u);
    {
        match ({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&u));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_69,) => {
                (*__tmp_69).put(((*(s).element(2_usize)).len() - 1) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}pub unsafe fn copy_20 ( mut first : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ , mut last : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ , mut out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    'loop_: while {
        let _a: *const std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__  = & first ;
        operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let _value: *mut Vec<libc::c_char>  = & mut ( * ((std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
                std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , RvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ :: operator_inc_9 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    return out;
}
pub unsafe fn accumulate_21(
    __return: *mut Vec<libc::c_char>,
    mut first : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    mut last : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: FnPtr<
        fn(
            *mut Vec<libc::c_char>,
            ParameterObject<Vec<libc::c_char>>,
            RvalueRef<Vec<libc::c_char>>,
        ),
    >,
) {
    let init = init.as_ptr() as *mut Vec<libc::c_char>;
    'loop_: while {
        let _a: *const std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = & first ;
        operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                temporary!(__tmp_71: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        &mut (*(temporary!(__tmp_70, {
                            temporary!(__tmp_71 = std::mem::replace(&mut (*init), vec![0]));
                            op .call ( &raw mut __tmp_70 , ParameterObject::bind(& mut __tmp_71) , RvalueRef ::bind ( & mut ( * ((std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) , )
                        }))),
                        vec![0],
                    );
                }
            };
        }
        std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_inc_9 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
    __return.write(std::mem::replace(&mut (*init), vec![0]));
    return;
}
pub unsafe fn allocator_allocate_22(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_23(
    self_: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_unique_ptr_int__std_default_delete_int__ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    return <CxxAllocator<std_unique_ptr_int__std_default_delete_int__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_24(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_25(
    _a0: LvalueRef<Const<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_unique_ptr_int__std_default_delete_int__>() as u64)
        as usize;
}
pub unsafe fn allocator_construct_26(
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
pub unsafe fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    let args = args.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
    {
        let __p: *mut std_unique_ptr_int__std_default_delete_int__ =
            (object as *mut ::libc::c_void).cast();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_28(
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
pub unsafe fn allocator_destroy_29(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_30(
    _a0: LvalueRef<CxxAllocator<std_unique_ptr_int__std_default_delete_int__>>,
    mut object: *mut std_unique_ptr_int__std_default_delete_int__,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_unique_ptr_int__std_default_delete_int__>;
    <std_unique_ptr_int__std_default_delete_int__ as Destructible>::destroy(LvalueRef::bind(
        &raw mut (*object),
    ));
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type IndirectionResult = RvalueRef<Vec<libc::c_char> >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<Vec<libc::c_char> > { let a =  a.as_ptr() as *const Self  ; RvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type IndirectionResult = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let a =  a.as_ptr() as *const Self  ; RvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__ ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_10 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Swappable for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type IndirectionResult = RvalueRef<Vec<libc::c_char>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> RvalueRef<Vec<libc::c_char>> {
        let a = a.as_ptr() as *const Self;
        RvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut Vec<libc::c_char>)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_9(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_10(
            LvalueRef::bind(&raw mut (*a)),
            0,
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ne_5 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_2 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ne_6 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    type IndirectionResult = LvalueRef<Vec<libc::c_char>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *mut Vec<libc::c_char>)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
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
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
