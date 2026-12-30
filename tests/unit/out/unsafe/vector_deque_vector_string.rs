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
pub struct std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ , }
impl std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { }
impl IteratorTraits for std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *mut CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<CxxVector<Vec<libc::c_char>> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , }
impl std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { }
impl IteratorTraits for std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *const CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std___cpp2rust_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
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
pub struct std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_
{
    pub __slots_: *mut *mut CxxVector<Vec<libc::c_char>>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *mut CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<CxxVector<Vec<libc::c_char>> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_
{
    pub __slots_: *mut *mut CxxVector<Vec<libc::c_char>>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { pub unsafe fn constructor_2 ( this: *mut Self , mut slots: *mut *mut CxxVector<Vec<libc::c_char>> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<CxxVector<Vec<libc::c_char>> >> { let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ ); return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( ( ( ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ ) ) ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ > { let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ ); ( * this ) . __position_ .prefix_inc() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *const CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_);
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ );
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ );
    return (((*a).__position_) != ((*b).__position_));
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    return (((*a).__position_) != ((*b).__position_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____
{
    slots_: *mut *mut CxxVector<Vec<libc::c_char>>,
    capacity_: usize,
    first_: usize,
    size_: usize,
}
impl std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { pub unsafe fn constructor_1 ( this: *mut Self , ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_6 ( this: *mut Self , other: LvalueRef<Const<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>, ) { let other = (other.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); ( { let _first: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __append_63_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( LvalueRef::bind(this ) , _first , _last , ) } ) ;
} pub unsafe fn constructor_7 ( this: *mut Self , other: RvalueRef<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >, ) { let other = (other.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = (this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = (this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return ( { let _index: usize  = ( * this ) . size_ ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __const_iterator ( LvalueRef::bind(this ) , _index , ) } ) ;
} pub unsafe fn operator_index_34 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ) ) ;
} pub unsafe fn front_38 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return LvalueRef ::bind ( & mut ( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_34 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , 0_usize , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ) ;
} pub unsafe fn back_40 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return LvalueRef ::bind ( & mut ( * ((( { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_34 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , _i , ) } ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ) ;
} pub unsafe fn push_back_42 ( this: LvalueRef<Self> , value: LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>, ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); let value = (value.as_ptr() as *const CxxVector<Vec<libc::c_char>> ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __link_back ( LvalueRef::bind(this ) , { let __p: *mut CxxVector<Vec<libc::c_char>>  = Box::leak(Box::new(<CxxVector<Vec<libc::c_char>> >::zero_init())); Constructor::construct((__p), ((value ).bind_lvalue_const(),)) ;
__p } , ) ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); { let __p = ( * ( * this ) . slots_ . offset ( ( ( ( ( * this ) . first_ ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); 'loop_: while ( ( ( * this ) . size_ ) > ( 0_usize ) ) { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = (this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); return { let mut __v: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); if ( ( ( * this ) . size_ ) < ( ( * this ) . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( ( ( * this ) . capacity_ ) == ( 0_usize ) ) { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut CxxVector<Vec<libc::c_char>> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut CxxVector<Vec<libc::c_char>> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( ( i ) < ( ( * this ) . size_ ) ) { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) = ( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( i ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut CxxVector<Vec<libc::c_char>> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut CxxVector<Vec<libc::c_char>> , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( ( ( ( ( ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ ) ) ) & ( ( ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) ) ) ) ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} pub unsafe fn emplace_back_44 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: __link_back ( LvalueRef::bind(this ) , { let __p: *mut CxxVector<Vec<libc::c_char>>  = Box::leak(Box::new(<CxxVector<Vec<libc::c_char>> >::zero_init())); Constructor::construct((__p), ()) ;
__p } , ) ;
return LvalueRef ::bind ( ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: back_40 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ;
} unsafe fn __append_63_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , mut last : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); 'loop_: while ( { let _a: *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = & first ; operator_ne_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) } ) { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: push_back_42 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const CxxVector<Vec<libc::c_char>> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut CxxVector<Vec<libc::c_char>> >()))) } } ;
} }
impl Default for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn default() -> Self { unsafe { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { slots_ : std::ptr::null_mut() , capacity_ : 0_usize , first_ : 0_usize , size_ : 0_usize , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_deque_int__std_allocator_int__);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        ({
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__ :: __append_63_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn begin_17(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return ({
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        });
    }
    pub unsafe fn operator_index_34(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*((std_deque_int__std_allocator_int__::operator_index_34(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn back_40(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_34(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_42(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        std_deque_int__std_allocator_int__::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new((*value))) as *mut i32),
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        {
            let __p = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __append_63_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_int__std_allocator_int__::push_back_42(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const i32)),
                ),
            );
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
    }
}
impl Default for std_deque_int__std_allocator_int__ {
    fn default() -> Self {
        unsafe {
            std_deque_int__std_allocator_int__ {
                slots_: std::ptr::null_mut(),
                capacity_: 0_usize,
                first_: 0_usize,
                size_: 0_usize,
            }
        }
    }
}
pub unsafe fn push_2(
    v: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let v = (v.as_ptr() as *mut CxxVector<Vec<libc::c_char>>);
    let s = (s.as_ptr() as *const Vec<libc::c_char>);
    CxxVector::push_back((v).bind_lvalue(), (s).bind_lvalue_const());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> ), |v| Constructor::construct((v), ()) );
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    object!(row, (CxxVector<Vec<libc::c_char>>), |row| {
        Constructor::construct((row), ())
    });
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_1 = std::slice::from_raw_parts(
                    (c"bc".as_ptr()),
                    (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: push_back_42 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , LvalueRef ::bind ( & row ) , ) ;
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_2 = std::slice::from_raw_parts(
                    (c"def".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"def".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: push_back_42 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , LvalueRef ::bind ( & row ) , ) ;
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: emplace_back_44 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ;
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back((((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: back_40 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ).bind_lvalue(), (temporary!(__tmp_3 = {let mut __tmp2 = (((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((1_usize ))) ).clone()); __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts( (c"x" .as_ptr() ), (0..).position(|i| *(c"x" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} )).bind_rvalue())
    };
    assert!((( ( (( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).size() ) == ( 2_usize ) ) ));
    assert!((( ( ( (( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).size() ) == ( 3_usize ) ) ) && ( ((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((2_usize ))) ) == { std::slice::from_raw_parts((c"def" .as_ptr() ), (0..).take_while(|&i| *(c"def" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    assert!((((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: back_40 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((0_usize ))) ) == { std::slice::from_raw_parts((c"bcx" .as_ptr() ), (0..).take_while(|&i| *(c"bcx" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ));
    object!(copy, (CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> ), |copy| Constructor::construct((copy), ((& mut v ).bind_lvalue_const(),)) );
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ((&mut *(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(copy ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((0_usize ))  as *mut Vec<libc::c_char> ), (temporary!(__tmp_6 = std::slice::from_raw_parts((c"z" .as_ptr() ), (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) as *mut Vec<libc::c_char> ),) { (__tmp_4, __tmp_5,) => { {( * __tmp_4 ) = std::mem::replace((&mut ( * __tmp_5 ) ), vec![0]) ;
} } }
    };
    (*match ((&mut *(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((1_usize ))  as *mut Vec<libc::c_char> ),) { (__tmp_7,) => { {if (0_usize ) >= (( * __tmp_7 ) ).len() - 1 { panic!("out of bounds access") }&mut (( &mut ( * __tmp_7 ) ) )[(0_usize )]} } }) = ( 'B' as libc::c_char ) ;
    assert!((( ((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((0_usize ))) ) == { std::slice::from_raw_parts((c"a" .as_ptr() ), (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(copy ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((0_usize ))) ) == { std::slice::from_raw_parts((c"z" .as_ptr() ), (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    assert!((( ((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((1_usize ))) ) == { std::slice::from_raw_parts((c"Bc" .as_ptr() ), (0..).take_while(|&i| *(c"Bc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(copy ).element((0_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((1_usize ))) ) == { std::slice::from_raw_parts((c"bc" .as_ptr() ), (0..).take_while(|&i| *(c"bc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) ));
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: pop_front ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ;
    assert!((((*(( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(v ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).element((0_usize ))) ) == { std::slice::from_raw_parts((c"bcx" .as_ptr() ), (0..).take_while(|&i| *(c"bcx" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ));
    assert!((( ( (( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: front_38 ( LvalueRef::bind(&raw mut (*(copy ).element((1_usize ))) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ).size() ) == ( 3_usize ) ) ));
    assert!((((row).size()) == (3_usize)));
    let mut d: std_deque_int__std_allocator_int__ = <std_deque_int__std_allocator_int__>::default();
    let _dtor_d = DestroyGuard::new(&raw mut d);
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    std_deque_int__std_allocator_int__::push_back_42(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(&first),
    );
    std_deque_int__std_allocator_int__::push_back_42(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(&last),
    );
    let r: *mut i32 = ((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut d)))
        .as_ptr() as *mut i32);
    (*r) = 5;
    let c: *const i32 = ((std_deque_int__std_allocator_int__::back_40(LvalueRef::bind(&raw mut d)))
        .as_ptr() as *mut i32);
    assert!(
        (((*((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut d),)).as_ptr()
            as *mut i32))
            == (5))
            && ((*c) == (2)))
    );
    object!(
        ints,
        std_deque_int__std_allocator_int__::constructor_6(LvalueRef::bind(&d))
    );
    (*((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut ints))).as_ptr()
        as *mut i32)) = 7;
    assert!(
        ((((*((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut ints),))
            .as_ptr() as *mut i32))
            == (7))
            && ((*((std_deque_int__std_allocator_int__::back_40(LvalueRef::bind(&raw mut ints),))
                .as_ptr() as *mut i32))
                == (2)))
            && ((*((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut d),))
                .as_ptr() as *mut i32))
                == (5)))
    );
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"text".as_ptr()),
        (0..)
            .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    push_2(LvalueRef::bind(&mut row), LvalueRef::bind(&text));
    text[(0_usize)] = ('n' as libc::c_char);
    push_2(LvalueRef::bind(&mut row), LvalueRef::bind(&text));
    ({
        let _v: *mut CxxVector<Vec<libc::c_char>> = &mut row;
        let _s: *const Vec<libc::c_char> = &(*(row).element((3_usize)));
        push_2(LvalueRef::bind(_v), LvalueRef::bind(_s))
    });
    assert!(
        (((((row).size()) == (6_usize))
            && ((*(row).element((3_usize))) == {
                std::slice::from_raw_parts(
                    (c"text".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
            && ((*(row).element((4_usize))) == {
                std::slice::from_raw_parts(
                    (c"next".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"next".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
    );
    assert!(
        (((*(row).element((5_usize))) == {
            std::slice::from_raw_parts(
                (c"text".as_ptr()),
                (0..)
                    .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }) && (((*(row).element((5_usize))).len() - 1) == (4_usize)))
    );
    return 0;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (), OrphanRuleMarker> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: *mut Self , __args: () ) { let () = __args; let a = (a.as_ptr() as *mut CxxAllocator<Self> ); & ( { let __p: *mut Self  = (( p as *mut ::libc::c_void ) ).cast(); (__p).write(<Self >::default() ) ;
__p } ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = (args.as_ptr() as *mut Self ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_7(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = (args.as_ptr() as *const Self ); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_6(__return, LvalueRef::bind(args )) ;
} }
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::move_assign is never defined") } }
pub unsafe fn __cpp2rust_init_globals() {}
