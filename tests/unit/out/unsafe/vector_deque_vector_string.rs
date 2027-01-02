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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *mut CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<CxxVector<Vec<libc::c_char>> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<libc::c_char>> ; type Pointer = *const CxxVector<Vec<libc::c_char>> ; type Reference = LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
    args: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> *mut CxxVector<Vec<libc::c_char>> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    let args = args.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    {
        return {
            let __p: *mut CxxVector<Vec<libc::c_char>> =
                Box::leak(Box::new(<CxxVector<Vec<libc::c_char>>>::zero_init()));
            Constructor::construct(__p, ((args).bind_lvalue_const(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
) -> *mut CxxVector<Vec<libc::c_char>> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    {
        return {
            let __p: *mut CxxVector<Vec<libc::c_char>> =
                Box::leak(Box::new(<CxxVector<Vec<libc::c_char>>>::zero_init()));
            Constructor::construct(__p, ());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_3(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
    args: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) -> *mut CxxVector<Vec<libc::c_char>> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    let args = args.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    {
        return __cpp2rust_new_node_0(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_4(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
) -> *mut CxxVector<Vec<libc::c_char>> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    {
        return __cpp2rust_new_node_1(LvalueRef::bind(allocator));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_5(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_2(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
    mut object: *mut CxxVector<Vec<libc::c_char>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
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
pub unsafe fn __cpp2rust_delete_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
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
pub unsafe fn __cpp2rust_copied_8(
    __return: *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>,
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_9(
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
impl std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { pub unsafe fn constructor_2(this: *mut Self, mut slots: *mut *mut CxxVector<Vec<libc::c_char>> , mut mask: usize , mut position: usize , ) { (&raw mut (*this).__slots_).write(slots ); (&raw mut (*this).__mask_).write(mask ); (&raw mut (*this).__position_).write(position ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<CxxVector<Vec<libc::c_char>> >> { let this =  this.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  ; return LvalueRef ::bind ( & ( * ( * ( * this ) . __slots_ . offset ( (   ( ( * this ) . __position_ ) & ( ( * this ) . __mask_ )   ) as isize ) ) ) ) ;
} pub unsafe fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  ; ( * this ) . __position_ .prefix_inc() ;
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
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_;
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
pub unsafe fn operator_ne_10(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
) -> bool {
    let a =  a.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  ;
    let b =  b.as_ptr() as *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  ;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_11(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) != ((*b).__position_);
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
    allocator_: CxxAllocator<CxxVector<Vec<libc::c_char>>>,
}
impl std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); } pub unsafe fn constructor_7(this: *mut Self, other: LvalueRef<Const<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>, ) { let other =  other.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; (&raw mut (*this).slots_).write(std::ptr::null_mut() ); (&raw mut (*this).capacity_).write(0_usize ); (&raw mut (*this).first_).write(0_usize ); (&raw mut (*this).size_).write(0_usize ); __cpp2rust_copied_8 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
  { let __object = this ; let _first: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::begin_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _last: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::end_23 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__append_70_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( LvalueRef::bind(__object) , _first , _last , ) }   ;
} pub unsafe fn constructor_9(this: *mut Self, other: RvalueRef<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >, ) { let other =  other.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; (&raw mut (*this).slots_).write(( * other ) . slots_ ); (&raw mut (*this).capacity_).write(( * other ) . capacity_ ); (&raw mut (*this).first_).write(( * other ) . first_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . slots_ = std::ptr::null_mut() ;
( * other ) . capacity_ = 0_usize ;
( * other ) . first_ = 0_usize ;
( * other ) . size_ = 0_usize ;
} pub unsafe fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this =  this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
} pub unsafe fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this =  this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return   { let _index: usize  = ( * this ) . size_ ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__const_iterator ( LvalueRef::bind(this ) , _index , ) }   ;
} pub unsafe fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return LvalueRef ::bind ( & mut ( * ( * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( i )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize ) ) ) ) ;
} pub unsafe fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return LvalueRef ::bind ( & mut ( * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , 0_usize , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ) ;
} pub unsafe fn back_43 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return LvalueRef ::bind ( & mut ( * ((  { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , _i , ) }   ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> ) ) ) ;
} pub unsafe fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>, ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; let value =  value.as_ptr() as *const CxxVector<Vec<libc::c_char>>  ;   { let __object = this ; let _value: *mut CxxVector<Vec<libc::c_char>>  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__new_63_const_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__link_back ( LvalueRef::bind(__object) , _value , ) }   ;
} pub unsafe fn pop_front ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;   { let _value: *mut CxxVector<Vec<libc::c_char>>  =   * ( * this ) . slots_ . offset ( (   ( ( * this ) . first_ ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__delete ( LvalueRef::bind(this ) , _value , ) }   ;
( * this ) . first_ .prefix_inc() ;
( * this ) . size_ .prefix_dec() ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; 'loop_: while   ( ( * this ) . size_ ) > ( 0_usize )   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::pop_front ( LvalueRef::bind(this ) , ) ;
} } unsafe fn __delete ( this: LvalueRef<Self> , mut value : *mut CxxVector<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; __cpp2rust_delete_6 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , value , ) ;
} unsafe fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this =  this.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return { let mut __v: std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = ZeroInitialization::zero_init(); std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_::constructor_2(&raw mut __v, ( * this ) . slots_ , ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize ) , ( ( * this ) . first_ ) . wrapping_add ( index ) ) ;
__v } ;
} unsafe fn __reserve_one ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; if   ( ( * this ) . size_ ) < ( ( * this ) . capacity_ )   { ;
return ;
;
} let mut capacity : usize = if   ( ( * this ) . capacity_ ) == ( 0_usize )   { 8_usize } else { ( ( * this ) . capacity_ ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : *mut *mut CxxVector<Vec<libc::c_char>> = Box::leak((0..capacity ).map(|_| std::ptr::null_mut()).collect::<Box<[*mut CxxVector<Vec<libc::c_char>> ]>>()) .as_mut_ptr() ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( ( * this ) . size_ )   { 'for_body: { ( * slots . offset ( ( i ) as isize ) ) =   * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( i )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize )   ;
} i .prefix_inc() ;
} } { let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut CxxVector<Vec<libc::c_char>> >()))) } } ;
( * this ) . slots_ = slots ;
( * this ) . capacity_ = capacity ;
( * this ) . first_ = 0_usize ;
} unsafe fn __link_back ( this: LvalueRef<Self> , mut value : *mut CxxVector<Vec<libc::c_char>> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__reserve_one ( LvalueRef::bind(this ) , ) ;
( * ( * this ) . slots_ . offset ( (   (   ( ( * this ) . first_ ) . wrapping_add ( ( * this ) . size_ )   ) & (   ( ( * this ) . capacity_ ) . wrapping_sub ( 1_usize )   )   ) as isize ) ) = value ;
( * this ) . size_ .prefix_inc() ;
} pub unsafe fn emplace_back_47 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<libc::c_char>> > { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;   { let __object = this ; let _value: *mut CxxVector<Vec<libc::c_char>>  = std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__new_63 ( LvalueRef::bind(this ) , ) ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__link_back ( LvalueRef::bind(__object) , _value , ) }   ;
return LvalueRef ::bind (  (std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>>   ) ;
} unsafe fn __new_63_const_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<Vec<libc::c_char>> >>, ) -> *mut CxxVector<Vec<libc::c_char>> { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; let args =  args.as_ptr() as *const CxxVector<Vec<libc::c_char>>  ; return __cpp2rust_new_element_3 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_63 ( this: LvalueRef<Self> , ) -> *mut CxxVector<Vec<libc::c_char>> { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; return __cpp2rust_new_element_4 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , ) ;
} unsafe fn __append_70_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( this: LvalueRef<Self> , mut first : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , mut last : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; 'loop_: while   { let _a: *const std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_  = & first ; operator_ne_10 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & last ) , ) }   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const CxxVector<Vec<libc::c_char>> ) ) ) , ) ;
std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut first ) , ) ;
} } }
impl Destructible for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::clear ( LvalueRef::bind(this ) , ) ;
{ let __p = ( * this ) . slots_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts_mut(__p,
            libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void) /
            ::std::mem::size_of::<*mut CxxVector<Vec<libc::c_char>> >()))) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_9(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_7(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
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
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_5(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_int__std_allocator_int__::push_back_45(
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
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
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub unsafe fn push_12(
    v: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    s: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let v = v.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let s = s.as_ptr() as *const Vec<libc::c_char>;
    CxxVector::push_back((v).bind_lvalue(), (s).bind_lvalue_const());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v,  CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  , |v| Constructor::construct( v , ()) );
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), ());
    object!(row, CxxVector<Vec<libc::c_char>>, |row| {
        Constructor::construct(row, ())
    });
    {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_0 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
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
                    c"bc".as_ptr(),
                    (0..).take_while(|&i| *(c"bc".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))
            .bind_rvalue(),
        )
    };
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , LvalueRef ::bind ( & row ) , ) ;
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut row).bind_lvalue(),
            (temporary!(
                __tmp_2 = std::slice::from_raw_parts(
                    c"def".as_ptr(),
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
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , LvalueRef ::bind ( & row ) , ) ;
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::emplace_back_47 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ;
    {
        temporary!(__tmp_3: Vec<libc::c_char> = ZeroInitialization::zero_init());
        CxxVector::push_back(( (std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>>   ).bind_lvalue(), (temporary!(__tmp_3 = {let mut __tmp2 =  ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 1_usize  )  ).clone() ; __tmp2.pop(); __tmp2.extend_from_slice(::std::slice::from_raw_parts(  c"x" .as_ptr()  , (0..).position(|i| *(c"x" .as_ptr() ).add(i) == 0).unwrap(), )); __tmp2.push(0); __tmp2} )).bind_rvalue())
    };
    assert!(   ( (  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) == ( 2_usize )    );
    assert!( (   ( (  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) == ( 3_usize )   ) && ( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 2_usize  )  ) == { std::slice::from_raw_parts( c"def" .as_ptr()  , (0..).take_while(|&i| *(c"def" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } )  );
    assert!( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 0_usize  )  ) == { std::slice::from_raw_parts( c"bcx" .as_ptr()  , (0..).take_while(|&i| *(c"bcx" .as_ptr() ).add(i) != 0).count() + 1).to_vec() }  );
    object!(copy,  CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  , |copy| Constructor::construct( copy , ((& mut v ).bind_lvalue_const(),)) );
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        match ( &mut *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(copy ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 0_usize  )  as *mut Vec<libc::c_char>  ,  temporary!(__tmp_6 = std::slice::from_raw_parts( c"z" .as_ptr()  , (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() ) as *mut Vec<libc::c_char>  ,) { (__tmp_4, __tmp_5,) => { {( * __tmp_4 ) = std::mem::replace( &mut ( * __tmp_5 )  , vec![0]) ;
} } }
    };
    (*match ( &mut *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 1_usize  )  as *mut Vec<libc::c_char>  ,) { (__tmp_7,) => { {if (0_usize ) >= (  * __tmp_7   ).len() - 1 { panic!("out of bounds access") }&mut (  &mut ( * __tmp_7 )   )[ 0_usize  ]} } }) =   'B' as libc::c_char   ;
    assert!( ( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 0_usize  )  ) == { std::slice::from_raw_parts( c"a" .as_ptr()  , (0..).take_while(|&i| *(c"a" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(copy ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 0_usize  )  ) == { std::slice::from_raw_parts( c"z" .as_ptr()  , (0..).take_while(|&i| *(c"z" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } )  );
    assert!( ( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 1_usize  )  ) == { std::slice::from_raw_parts( c"Bc" .as_ptr()  , (0..).take_while(|&i| *(c"Bc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(copy ).element( 0_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 1_usize  )  ) == { std::slice::from_raw_parts( c"bc" .as_ptr()  , (0..).take_while(|&i| *(c"bc" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } )  );
    std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::pop_front ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ;
    assert!( ( *(  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(v ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).element( 0_usize  )  ) == { std::slice::from_raw_parts( c"bcx" .as_ptr()  , (0..).take_while(|&i| *(c"bcx" .as_ptr() ).add(i) != 0).count() + 1).to_vec() }  );
    assert!(   ( (  * ((std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind(&raw mut (*(copy ).element( 1_usize  )) ) , ) ).as_ptr() as *mut CxxVector<Vec<libc::c_char>> )   ).size() ) == ( 3_usize )    );
    assert!(((row).size()) == (3_usize));
    object!(d, std_deque_int__std_allocator_int__::constructor_1());
    let mut first: i32 = 1;
    let mut last: i32 = 2;
    std_deque_int__std_allocator_int__::push_back_45(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(&first),
    );
    std_deque_int__std_allocator_int__::push_back_45(
        LvalueRef::bind(&raw mut d),
        LvalueRef::bind(&last),
    );
    let r: *mut i32 = (std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut d)))
        .as_ptr() as *mut i32;
    (*r) = 5;
    let c: *const i32 = (std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(&raw mut d)))
        .as_ptr() as *mut i32;
    assert!(
        ((*((std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut d),)).as_ptr()
            as *mut i32))
            == (5))
            && ((*c) == (2))
    );
    object!(
        ints,
        std_deque_int__std_allocator_int__::constructor_7(LvalueRef::bind(&d))
    );
    (*((std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut ints))).as_ptr()
        as *mut i32)) = 7;
    assert!(
        ((*((std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut ints),)).as_ptr()
            as *mut i32))
            == (7))
            && ((*((std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(&raw mut ints),))
                .as_ptr() as *mut i32))
                == (2))
            && ((*((std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut d),))
                .as_ptr() as *mut i32))
                == (5))
    );
    let mut text: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"text".as_ptr(),
        (0..)
            .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_text = DestroyGuard::new(&raw mut text);
    push_12(LvalueRef::bind(&mut row), LvalueRef::bind(&text));
    text[0_usize] = 'n' as libc::c_char;
    push_12(LvalueRef::bind(&mut row), LvalueRef::bind(&text));
    {
        let _v: *mut CxxVector<Vec<libc::c_char>> = &mut row;
        let _s: *const Vec<libc::c_char> = &(*(row).element(3_usize));
        push_12(LvalueRef::bind(_v), LvalueRef::bind(_s))
    };
    assert!(
        (((row).size()) == (6_usize))
            && ((*(row).element(3_usize)) == {
                std::slice::from_raw_parts(
                    c"text".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
            && ((*(row).element(4_usize)) == {
                std::slice::from_raw_parts(
                    c"next".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"next".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
    );
    assert!(
        ((*(row).element(5_usize)) == {
            std::slice::from_raw_parts(
                c"text".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"text".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }) && (((*(row).element(5_usize)).len() - 1) == (4_usize))
    );
    return 0;
}
pub unsafe fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}pub unsafe fn allocator_allocate_14 ( self_: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >, mut n : usize , mut _a2 : *const ::libc::c_void , ) -> *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____{
    let self_ =  self_.as_ptr() as *mut CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  ;
    return <CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_15(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_16(
    _a0: LvalueRef<Const<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >>,
) -> usize {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  ;
    return   (   (   ( - 1_i32 as usize ) as usize   ) . wrapping_div ( 2_usize ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>() as u64   ) as usize   ;
}
pub unsafe fn allocator_construct_17(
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
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    args: RvalueRef<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  ;
    let args =  args.as_ptr() as *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    {
        let __p: *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = (  object as *mut ::libc::c_void   ).cast();
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_9(__p, RvalueRef::bind(args )) ;
        __p
    };
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    args: LvalueRef<Const<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  ;
    let args =  args.as_ptr() as *const std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  ;
    {
        let __p: *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____  = (  object as *mut ::libc::c_void   ).cast();
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_7(__p, LvalueRef::bind(args )) ;
        __p
    };
}
pub unsafe fn allocator_construct_20(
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
pub unsafe fn allocator_destroy_21(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_22(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : *mut std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  ;
    <std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * object ) ) , ) ;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (), OrphanRuleMarker> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: *mut Self , __args: () ) { let () = __args; let a =  a.as_ptr() as *mut CxxAllocator<Self>  ; & ( { let __p: *mut Self  = (  p as *mut ::libc::c_void   ).cast(); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_1(__p) ;
__p } ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_9(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_7(__return, LvalueRef::bind(args )) ;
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
