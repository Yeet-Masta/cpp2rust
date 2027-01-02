extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<i8>> ; type Pointer = Ptr< CxxVector<Vec<i8>> > ; type Reference = LvalueRef<CxxVector<Vec<i8>> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true__ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<i8>> ; type Pointer = Ptr< CxxVector<Vec<i8>> > ; type Reference = LvalueRef<Const<CxxVector<Vec<i8>> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
    args: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> Ptr<CxxVector<Vec<i8>>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<CxxVector<Vec<i8>> as ZeroInitialization>::zero_init());
            CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
) -> Ptr<CxxVector<Vec<i8>>> {
    let allocator = allocator.const_cast();
    {
        return {
            let __p = Ptr::alloc(<CxxVector<Vec<i8>> as ZeroInitialization>::zero_init());
            CxxVector::construct(__p.clone(), ());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_3(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
    args: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> Ptr<CxxVector<Vec<i8>>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_0(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_4(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
) -> Ptr<CxxVector<Vec<i8>>> {
    let allocator = allocator.const_cast();
    {
        return { __cpp2rust_new_node_1(LvalueRef::bind((allocator).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_5(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_2(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_6(
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
    mut object: Ptr<CxxVector<Vec<i8>>>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = (object).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_7(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_8(
    __return: Ptr<CxxAllocator<CxxVector<Vec<i8>>>>,
    allocator: LvalueRef<Const<CxxAllocator<CxxVector<Vec<i8>>>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_9(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<CxxVector<Vec<i8>>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____false_ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<i8>> ; type Pointer = Ptr< CxxVector<Vec<i8>> > ; type Reference = LvalueRef<CxxVector<Vec<i8>> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<CxxVector<Vec<i8>>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< CxxVector<Vec<i8>> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<CxxVector<Vec<i8>> >> { let this = this.const_cast(); return LvalueRef ::bind (   elem!(field!(this , __slots_).cloned() ,   field!(this , __position_).read() & field!(this , __mask_).read()   ) .read()   ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { type DifferenceType = isize ; type ValueType = CxxVector<Vec<i8>> ; type Pointer = Ptr< CxxVector<Vec<i8>> > ; type Reference = LvalueRef<Const<CxxVector<Vec<i8>> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_10(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
pub fn operator_ne_11(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } != { field!(b, __position_).read() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<CxxVector<Vec<i8>>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<CxxVector<Vec<i8>>>,
}
impl std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, slots_).write(Ptr::<Ptr< CxxVector<Vec<i8>> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(CxxAllocator::zero_init() ); } pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< CxxVector<Vec<i8>> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize );   { __cpp2rust_copied_8 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__append_70_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , ) }   ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(field!(other, slots_).cloned() ); field!(this, capacity_).write(field!(other, capacity_).read() ); field!(this, first_).write(field!(other, first_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, allocator_).write(Default::default() ); field!(other, slots_) .write( Ptr::<Ptr< CxxVector<Vec<i8>> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = this.const_cast(); return   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) }   ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = this.const_cast(); return   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__const_iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , ) }   ;
} pub fn operator_index_37 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<CxxVector<Vec<i8>> > { let this = this.as_pointer(); return LvalueRef ::bind (   elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( i ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   ) ;
} pub fn front_41 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<i8>> > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_37 ( LvalueRef::bind((  this   ).clone()) , 0_usize , ) }   ).as_pointer() ) ;
} pub fn back_43 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<i8>> > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index_37 ( LvalueRef::bind((  this   ).clone()) , ( field!(this , size_).read() ) . wrapping_sub ( 1_usize ) , ) }   ).as_pointer() ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<CxxVector<Vec<i8>> >>, ) { let this = this.as_pointer(); let value = value.const_cast();   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__new_63_const_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__delete ( LvalueRef::bind(this.clone()) ,   elem!(field!(this , slots_).cloned() ,   field!(this , first_).read() & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   , ) }   ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while   field!(this , size_).read() > 0_usize   {   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::pop_front ( LvalueRef::bind(this.clone()) , ) }   ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< CxxVector<Vec<i8>> > , ) { let this = this.as_pointer();   { __cpp2rust_delete_6 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) }   ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_::constructor_2(__v.as_pointer(), field!(this , slots_).cloned() , ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) , ( field!(this , first_).read() ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   field!(this , size_).read() < field!(this , capacity_).read()   { ;
return ;
;
} let mut capacity : usize = if   field!(this , capacity_).read() == 0_usize   { 8_usize } else { ( field!(this , capacity_).read() ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< CxxVector<Vec<i8>> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<CxxVector<Vec<i8>>>::null()).collect::<Box<[Ptr< CxxVector<Vec<i8>> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < field!(this , size_).read()   { 'for_body: { elem!(slots , i ) .write(   elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( i ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   ) ;
} i . prefix_inc () ;
} } field!(this , slots_).cloned() .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< CxxVector<Vec<i8>> > , ) { let this = this.as_pointer();   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__reserve_one ( LvalueRef::bind(this.clone()) , ) }   ;
elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( field!(this , size_).read() ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} pub fn emplace_back_47 ( this: LvalueRef<Self> , ) -> LvalueRef<CxxVector<Vec<i8>> > { let this = this.as_pointer();   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::__new_63 ( LvalueRef::bind(this.clone()) , ) }   , ) }   ;
return LvalueRef ::bind ( (  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) ;
} fn __new_63_const_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Self> , args: LvalueRef<Const<CxxVector<Vec<i8>> >>, ) -> Ptr< CxxVector<Vec<i8>> > { let this = this.as_pointer(); let args = args.const_cast(); return   { __cpp2rust_new_element_3 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_63 ( this: LvalueRef<Self> , ) -> Ptr< CxxVector<Vec<i8>> > { let this = this.as_pointer(); return   { __cpp2rust_new_element_4 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , ) }   ;
} fn __append_70_class_std___cpp2rust_deque_iterator_class_std_vector_class_std_basic_string_char_____true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , last : std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while   { operator_ne_10 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   {   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
std___cpp2rust_deque_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , slots_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_9(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            elem!(
                field!(this, slots_).cloned(),
                ((field!(this, first_).read()).wrapping_add(i))
                    & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
            )
            .read(),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .as_pointer(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(this.clone()), {
                std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((value).clone()),
                )
            })
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_7(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                field!(this, slots_).cloned(),
                (field!(this, capacity_).read()).wrapping_sub(1_usize),
                (field!(this, first_).read()).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if field!(this, size_).read() < field!(this, capacity_).read() {
            return;
        }
        let mut capacity: usize = if field!(this, capacity_).read() == 0_usize {
            8_usize
        } else {
            (field!(this, capacity_).read()).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size_).read() {
                'for_body: {
                    elem!(slots, i).write(
                        elem!(
                            field!(this, slots_).cloned(),
                            ((field!(this, first_).read()).wrapping_add(i))
                                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                        )
                        .read(),
                    );
                }
                i.prefix_inc();
            }
        }
        field!(this, slots_).cloned().delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone()))
        };
        elem!(
            field!(this, slots_).cloned(),
            ((field!(this, first_).read()).wrapping_add(field!(this, size_).read()))
                & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while {
            operator_ne_11(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            };
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn push_12(v: LvalueRef<CxxVector<Vec<i8>>>, s: LvalueRef<Const<Vec<i8>>>) {
    let v = v.as_pointer();
    let s = s.const_cast();
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        ((s).clone()).bind_lvalue_const(),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v,  CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  , |v| CxxVector::construct( v.clone() , ()) );
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), ());
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), ());
    object!(row, CxxVector<Vec<i8>>, |row| CxxVector::construct(
        row.clone(),
        ()
    ));
    {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"bc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    {
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , LvalueRef ::bind ( row .as_pointer() ) , )
    };
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (row.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"def")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ))
            .bind_rvalue(),
        )
    };
    {
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::push_back_45 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , LvalueRef ::bind ( row .as_pointer() ) , )
    };
    {
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::emplace_back_47 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , )
    };
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(((  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , ) }   ).as_pointer() ).bind_lvalue(), (temporary!(__tmp_3 = Rc::new(RefCell::new({let mut r =  { ( *({ ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 1_usize  ) }) .upgrade().deref()  ).clone() } ; r.pop(); (Ptr::<i8 >::from_string_literal(b"x" ) ).with_c_str(|__s| r.extend_from_slice(__s)); r.push(0); r} )))).bind_rvalue())
    };
    assert!({
        ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).size() == 2_usize
    });
    assert!({
        (   ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).size() == 3_usize   ) && ( match ( { ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 2_usize  ) }  ,) { (__tmp_4,) => { (Ptr::<i8 >::from_string_literal(b"def" ) ).with_c_str(|__s| ( *__tmp_4.upgrade().deref()  )[..( *__tmp_4.upgrade().deref()  ).len().saturating_sub(1)] == *__s) } } )
    });
    assert!({
        match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::back_43 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 0_usize  )
        },)
        {
            (__tmp_5,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                (*__tmp_5.upgrade().deref())[..(*__tmp_5.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        }
    });
    object!(mut copy,  CxxVector<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____>  , |copy| CxxVector::construct( copy , ((v .as_pointer() ).bind_lvalue_const(),)) );
    {
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind((copy ).element( 0_usize  ) ) , ) }   ).as_pointer().upgrade().deref()  ).element( 0_usize  )
            },
            temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            ),
        ) {
            (__tmp_6, __tmp_7) => {
                __tmp_6.write(__tmp_7.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        }
    };
    match ( { ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 1_usize  ) }  ,) { (__tmp_9,) => { {if (0_usize ) >= ( *__tmp_9.upgrade().deref()  ).len() - 1 { panic!("out of bounds access") }__tmp_9 .decay().offset(( 0_usize  ) as isize)} } } .write(   'B' as i8   ) ;
    assert!({
        (match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 0_usize  )
        },)
        {
            (__tmp_10,) => (Ptr::<i8>::from_string_literal(b"a")).with_c_str(|__s| {
                (*__tmp_10.upgrade().deref())
                    [..(*__tmp_10.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        }) && (match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind((copy ).element( 0_usize  ) ) , ) }   ).as_pointer().upgrade().deref()  ).element( 0_usize  )
        },)
        {
            (__tmp_11,) => (Ptr::<i8>::from_string_literal(b"z")).with_c_str(|__s| {
                (*__tmp_11.upgrade().deref())
                    [..(*__tmp_11.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        })
    });
    assert!({
        (match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 0_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 1_usize  )
        },)
        {
            (__tmp_12,) => (Ptr::<i8>::from_string_literal(b"Bc")).with_c_str(|__s| {
                (*__tmp_12.upgrade().deref())
                    [..(*__tmp_12.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        }) && (match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind((copy ).element( 0_usize  ) ) , ) }   ).as_pointer().upgrade().deref()  ).element( 1_usize  )
        },)
        {
            (__tmp_13,) => (Ptr::<i8>::from_string_literal(b"bc")).with_c_str(|__s| {
                (*__tmp_13.upgrade().deref())
                    [..(*__tmp_13.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        })
    });
    {
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::pop_front ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , )
    };
    assert!({
        match ({
            ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind( { ( *v.borrow()  ).element( 1_usize  ) }  ) , ) }   ).as_pointer().upgrade().deref()  ).element( 0_usize  )
        },)
        {
            (__tmp_14,) => (Ptr::<i8>::from_string_literal(b"bcx")).with_c_str(|__s| {
                (*__tmp_14.upgrade().deref())
                    [..(*__tmp_14.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        }
    });
    assert!({
        ( *(  { std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::front_41 ( LvalueRef::bind((copy ).element( 1_usize  ) ) , ) }   ).as_pointer().upgrade().deref()  ).size() == 3_usize
    });
    assert!({ (*row.borrow()).size() == 3_usize });
    object!(d, std_deque_int__std_allocator_int__::constructor_1());
    let first: Value<i32> = Rc::new(RefCell::new(1));
    let last: Value<i32> = Rc::new(RefCell::new(2));
    {
        std_deque_int__std_allocator_int__::push_back_45(
            LvalueRef::bind(d.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
        )
    };
    {
        std_deque_int__std_allocator_int__::push_back_45(
            LvalueRef::bind(d.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    };
    let r: Ptr<i32> =
        ({ std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(d.as_pointer())) })
            .as_pointer();
    r.write(5);
    let c: Ptr<i32> =
        ({ std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(d.as_pointer())) })
            .as_pointer();
    assert!(
        ((({ std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(d.as_pointer()),) })
            .as_pointer()
            .read())
            == 5)
            && ((c.read()) == 2)
    );
    object!(
        ints,
        std_deque_int__std_allocator_int__::constructor_7(LvalueRef::bind(d.as_pointer()))
    );
    ({ std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(ints.as_pointer())) })
        .as_pointer()
        .write(7);
    assert!(
        ((({ std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(ints.as_pointer()),) })
            .as_pointer()
            .read())
            == 7)
            && ((({
                std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(ints.as_pointer()))
            })
            .as_pointer()
            .read())
                == 2)
            && ((({
                std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(d.as_pointer()))
            })
            .as_pointer()
            .read())
                == 5)
    );
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"text")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    {
        push_12(
            LvalueRef::bind(row.as_pointer()),
            LvalueRef::bind(text.as_pointer()),
        )
    };
    (*text.borrow_mut())[0_usize] = 'n' as i8;
    {
        push_12(
            LvalueRef::bind(row.as_pointer()),
            LvalueRef::bind(text.as_pointer()),
        )
    };
    {
        push_12(
            LvalueRef::bind(row.as_pointer()),
            LvalueRef::bind({ (*row.borrow()).element(3_usize) }),
        )
    };
    assert!({
        ((*row.borrow()).size() == 6_usize)
            && (match ({ (*row.borrow()).element(3_usize) },) {
                (__tmp_15,) => (Ptr::<i8>::from_string_literal(b"text")).with_c_str(|__s| {
                    (*__tmp_15.upgrade().deref())
                        [..(*__tmp_15.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
            && (match ({ (*row.borrow()).element(4_usize) },) {
                (__tmp_16,) => (Ptr::<i8>::from_string_literal(b"next")).with_c_str(|__s| {
                    (*__tmp_16.upgrade().deref())
                        [..(*__tmp_16.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            })
    });
    assert!({
        (match ({ (*row.borrow()).element(5_usize) },) {
            (__tmp_17,) => (Ptr::<i8>::from_string_literal(b"text")).with_c_str(|__s| {
                (*__tmp_17.upgrade().deref())
                    [..(*__tmp_17.upgrade().deref()).len().saturating_sub(1)]
                    == *__s
            }),
        }) && (((*({ (*row.borrow()).element(5_usize) }).upgrade().deref()).len() - 1) == 4_usize)
    });
    return 0;
}
pub fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}pub fn allocator_allocate_14 ( self_: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >, mut n : usize , mut _a2 : AnyPtr , ) -> Ptr< std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >{
    let self_ = self_.as_pointer();
    return <CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_max_size_15(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_16(
    _a0: LvalueRef<Const<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(40usize as u64)
        as usize;
}
pub fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : Ptr< std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >,
    args: RvalueRef<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >();
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_9(__p.clone(), RvalueRef::bind((args ).clone() )) ;
        __p
    };
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : Ptr< std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >,
    args: LvalueRef<Const<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object ).to_any() ).reinterpret_cast::<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >();
        std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_7(__p.clone(), LvalueRef::bind((args ).clone() )) ;
        __p
    };
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_21(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_22(
    _a0: LvalueRef<CxxAllocator<std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____> >,
    mut object : Ptr< std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >,
) {
    let _a0 = _a0.as_pointer();
    {
        <std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ as Destructible>::destroy ( LvalueRef::bind((object ).clone()) , )
    };
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self> , (), OrphanRuleMarker> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn emplace_construct ( a: LvalueRef<CxxAllocator<Self> >, p: Ptr< Self > , __args: () ) { let () = __args; let a = a.as_pointer(); & ( { let __p = ((p ).to_any() ).reinterpret_cast::<Self >(); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_1(__p.clone()) ;
__p } ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_9(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_7(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_allocator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {}
