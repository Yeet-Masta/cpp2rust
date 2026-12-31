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
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8>>) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        object!(position, (RandomAccessIterator<i8>), |position| {
            Constructor::construct(
                (position.clone()),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).const_cast(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        {
            let __n: Value<isize> = Rc::new(RefCell::new((n)));
            SubtractionAssignment::subtraction_assignment(
                (field_ptr!(this, base_)).bind_lvalue(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i8>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i8>>) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        Constructor::construct(
            (__return.clone()),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i8> {
        let this = this.const_cast();
        object!(position, (RandomAccessIterator<i8>), |position| {
            Constructor::construct(
                (position.clone()),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___
{
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<i32 >> { let this = this.const_cast(); object!(position, (RandomAccessIterator<i32> ), |position| Constructor::construct((position.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).const_cast() ) ;
} pub fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { let this = this.const_cast(); { temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_0, {let __n: Value<isize> = Rc::new(RefCell::new((n ))); Subtraction::subtraction((__tmp_0.as_pointer()), (field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, base_).write(RandomAccessIterator::default());
    }
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        Constructor::construct(
            (__return.clone()),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        object!(position, (RandomAccessIterator<i32>), |position| {
            Constructor::construct(
                (position.clone()),
                ((field_ptr!(this, base_)).bind_lvalue_const(),),
            )
        });
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return LvalueRef::bind(
            (Indirection::indirection((position.as_pointer()).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind({
            temporary!(__tmp_1: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(( ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_add ( LvalueRef::bind((this ).clone()) , n , ) } ) ) )))) , ) } ) ).as_pointer()
        });
    }    pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_pointer();
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = (( * this .upgrade().deref() ) ).clone() ;
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return old;
    }    pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_post_dec_11 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_pointer();
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = (( * this .upgrade().deref() ) ).clone() ;
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return old;
    }    pub fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        {
            temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_2, {let __n: Value<isize> = Rc::new(RefCell::new((n ))); Subtraction::subtraction((__tmp_2.as_pointer()), (field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }    pub fn operator_sub ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        {
            temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_3, {let __n: Value<isize> = Rc::new(RefCell::new((n ))); Addition::addition((__tmp_3.as_pointer()), (field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        };
    }    pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        {
            let __n: Value<isize> = Rc::new(RefCell::new((n)));
            SubtractionAssignment::subtraction_assignment(
                (field_ptr!(this, base_)).bind_lvalue(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        return LvalueRef::bind((this).clone());
    }    pub fn operator_sub_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        {
            let __n: Value<isize> = Rc::new(RefCell::new((n)));
            AdditionAssignment::addition_assignment(
                (field_ptr!(this, base_)).bind_lvalue(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        };
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_int_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let mut position: Ptr<i32> = this.with(|__s| __s.base_.clone());
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_4, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_4.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_5, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_6, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_6.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_7, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_7.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_ne_2(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_8: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_8, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_8.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_9, ( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_9.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_lt_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        LessThanComparable::is_less((temporary!(__tmp_10, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_10.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_11, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_11.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_gt_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        LessThanComparable::is_less((temporary!(__tmp_12, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_12.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_13, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_13.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_le_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! ( ( LessThanComparable::is_less((temporary!(__tmp_14, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_14.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_15, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_15.as_pointer() , ) } ) )).bind_lvalue_const()) ) )
    };
}
pub fn operator_ge_6(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! ( ( LessThanComparable::is_less((temporary!(__tmp_16, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_16.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_17, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_17.as_pointer() , ) } ) )).bind_lvalue_const()) ) )
    };
}
pub fn operator_sub_7(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_19,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_19.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_21,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_21.as_pointer() , )
                })
            ),
        ) {
            (__tmp_18, __tmp_20) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_18).clone()).bind_lvalue_const(),
                    ((__tmp_20).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
pub fn operator_sub_8(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((({ std_reverse_iterator_int_ptr_::base(LvalueRef::bind((b).clone())) })
        - ({ std_reverse_iterator_int_ptr_::base(LvalueRef::bind((a).clone())) }))
        as i64 as isize);
}
pub fn operator_sub_9(
    a: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___>,
    >,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_23: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_23,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((b ).clone()) , __tmp_23.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_25,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::base ( LvalueRef::bind((a ).clone()) , __tmp_25.as_pointer() , )
                })
            ),
        ) {
            (__tmp_22, __tmp_24) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_22).clone()).bind_lvalue_const(),
                    ((__tmp_24).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
pub fn make_reverse_iterator_10(mut it: Ptr<i32>) -> std_reverse_iterator_int_ptr_ {
    return {
        let __v: Value<std_reverse_iterator_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_int_ptr_::constructor_2(__v.as_pointer(), (it).clone());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4,])))).decay()),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut digits: i32 = 0;
    {
        let it : Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(( { vector_rbegin_11 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )) ;
        'loop_: while {
            temporary!(__tmp_26: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        ({ vector_rend_12(LvalueRef::bind(v.as_pointer()),) })
                    ))
                );
                operator_ne_1(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_26.as_pointer()),
                )
            })
        } {
            'for_body: {
                digits = ( ( digits * 10 ) + ((( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) } ) ).as_pointer().read()) ) ;
            }
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_28: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( digits == 4321 ) ) && ( ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(( ( { std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ :: operator_add ( LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(( { vector_crbegin_13 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )))) , 1_isize , ) } ) ) )))) , ) } ) ).const_cast().read()) == 3 ) ) && ( ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_index ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(( { vector_rbegin_11 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )))) , 2_isize , ) } ) ).as_pointer().read()) == 2 ) ) ))
    };
    {
        temporary!(__tmp_30: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_30 = Rc::new(RefCell::new(
                        ({ vector_rend_12(LvalueRef::bind(v.as_pointer()),) })
                    ))
                );
                temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        ({ vector_rbegin_11(LvalueRef::bind(v.as_pointer()),) })
                    ))
                );
                operator_sub_7(
                    LvalueRef::bind(__tmp_30.as_pointer()),
                    LvalueRef::bind(__tmp_31.as_pointer()),
                )
            }) == 4_isize)
                && ({
                    temporary!(
                        __tmp_32 = Rc::new(RefCell::new(
                            ({ vector_rbegin_11(LvalueRef::bind(v.as_pointer()),) })
                        ))
                    );
                    temporary!(
                        __tmp_33 = Rc::new(RefCell::new(
                            ({ vector_rend_12(LvalueRef::bind(v.as_pointer()),) })
                        ))
                    );
                    operator_lt_3(
                        LvalueRef::bind(__tmp_32.as_pointer()),
                        LvalueRef::bind(__tmp_33.as_pointer()),
                    )
                }))
        )
    };
    {
        temporary!(__tmp_34: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_34 = Rc::new(RefCell::new(( { vector_rbegin_11 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )))) , ) } ) ).as_pointer() .write( 9 )
    };
    assert!(((({ (*v.borrow()).back() }).read()) == 9));
    object!(found, (std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ ), |found| { temporary!(__tmp_35: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_36: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));({ temporary!(__tmp_37 = Rc::new(RefCell::new(2 ))); {let __it = (temporary!(__tmp_35 = Rc::new(RefCell::new(( { vector_rbegin_11 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )))).bind_parameter_object(); let __last = (temporary!(__tmp_36 = Rc::new(RefCell::new(( { vector_rend_12 ( LvalueRef ::bind ( v .as_pointer() ) , ) } ) )))).bind_parameter_object(); let __value = <i32 >::reference_from((__tmp_37.as_pointer()).bind_lvalue_const()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) && !Cpp17EqualityComparable::is_equal( Indirection::indirection(__it.as_pointer().bind_lvalue_const()), __value.clone(), ) { PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } Constructor::construct((found.clone()), (__it.as_pointer().bind_rvalue(),));}  })  });
    {
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(found .as_pointer() ) , ) } ) ).as_pointer().read()) == 2 ) ) && ( ( ((Indirection::indirection((temporary!(__tmp_38, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(found .as_pointer() ) , __tmp_38.as_pointer() , ) } ) )).bind_lvalue_const())).as_pointer() .read()) == 3 ) ) ))
    };
    {
        temporary!(__tmp_39: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_39 = Rc::new(RefCell::new(
                    ({ vector_rbegin_11(LvalueRef::bind(v.as_pointer()),) })
                ))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_40 = Rc::new(RefCell::new(
                    ({ vector_rend_12(LvalueRef::bind(v.as_pointer()),) })
                ))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    assert!(
        (((({ (*v.borrow()).front() }).read()) == 9) && ((({ (*v.borrow()).back() }).read()) == 1))
    );
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_43: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_42,
                ({
                    temporary!(__tmp_43 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_14(
                        __tmp_42.as_pointer(),
                        ({ basic_string_rbegin_15(LvalueRef::bind(s.as_pointer())) }),
                        ({ basic_string_rend_16(LvalueRef::bind(s.as_pointer())) }),
                        LvalueRef::bind(__tmp_43.as_pointer()),
                    )
                })
            ),)
            {
                (__tmp_41,) => {
                    (Ptr::<i8>::from_string_literal(b"cba")).with_c_str(|__s| {
                        (*__tmp_41.upgrade().deref())
                            [..(*__tmp_41.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    let constant: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"xyz")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_constant = DestroyGuard::new(&constant);
    {
        temporary!(__tmp_44: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(( { basic_string_rbegin_17 ( LvalueRef ::bind ( constant .as_pointer() ) , ) } ) )))) , ) } ) ).const_cast().read()) as i32 ) == ( ( 'z' as i8 ) as i32 ) ) ) && ( ( ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( { prev_18 ( ( { basic_string_crend_19 ( LvalueRef ::bind ( constant .as_pointer() ) , ) } ) , 1_isize , ) } ) )))) , ) } ) ).const_cast().read()) as i32 ) == ( ( 'x' as i8 ) as i32 ) ) ) ))
    };
    let numbers: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    {
        temporary!(__tmp_46: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((({
                std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(temporary!(
                    __tmp_46 = Rc::new(RefCell::new(({ rbegin_20(numbers.decay(),) })))
                )))
            })
            .as_pointer()
            .read())
                == 3)
                && (({
                    temporary!(__tmp_47 = Rc::new(RefCell::new(({ rend_21(numbers.decay(),) }))));
                    temporary!(__tmp_48 = Rc::new(RefCell::new(({ rbegin_20(numbers.decay(),) }))));
                    operator_sub_8(
                        LvalueRef::bind(__tmp_47.as_pointer()),
                        LvalueRef::bind(__tmp_48.as_pointer()),
                    )
                }) == 3_isize))
        )
    };
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from(([4, 5, 6]))));
    {
        temporary!(__tmp_49: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((({
                std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(temporary!(
                    __tmp_49 = Rc::new(RefCell::new(
                        ({ array_rbegin_22(LvalueRef::bind(array.as_pointer()),) })
                    ))
                )))
            })
            .as_pointer()
            .read())
                == 6)
                && ((({
                    std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(temporary!(
                        __tmp_50 = Rc::new(RefCell::new(
                            ({ rbegin_23(LvalueRef::bind(array.as_pointer()),) })
                        ))
                    )))
                })
                .as_pointer()
                .read())
                    == 6))
        )
    };
    let reversed: Value<std_reverse_iterator_int_ptr_> = Rc::new(RefCell::new(
        ({ make_reverse_iterator_10(numbers.decay().offset((2) as isize)) }),
    ));
    assert!(
        ((({
            std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(reversed.as_pointer()))
        })
        .as_pointer()
        .read())
            == 2)
    );
    return 0;
}
pub fn advance_by_24(
    it: LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ :: operator_add_assign ( LvalueRef::bind((it ).clone()) , ( n as isize ) , ) ;
}
pub fn advance_25(
    it: LvalueRef<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_24(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn prev_18(
    it: std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    mut n: isize,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let it: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(it));
    ({ advance_25(LvalueRef::bind(it.as_pointer()), (-n as i64)) });
    return (*it.borrow()).clone();
}
pub fn rbegin_23(c: LvalueRef<Box<[i32]>>) -> std_reverse_iterator_int_ptr_ {
    let c = c.as_pointer();
    return ({ array_rbegin_22(LvalueRef::bind((c).clone())) });
}
pub fn rbegin_20(array: Ptr<i32>) -> std_reverse_iterator_int_ptr_ {
    return {
        let __v: Value<std_reverse_iterator_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_int_ptr_::constructor_2(
            __v.as_pointer(),
            array.offset((3_u64) as isize),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn rend_21(array: Ptr<i32>) -> std_reverse_iterator_int_ptr_ {
    return {
        let __v: Value<std_reverse_iterator_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_int_ptr_::constructor_2(__v.as_pointer(), array.offset((0) as isize));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn array_end_26(self_: LvalueRef<Box<[i32]>>) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return (self_.decay()).offset((3_u64) as isize);
}
pub fn array_rbegin_22(self_: LvalueRef<Box<[i32]>>) -> std_reverse_iterator_int_ptr_ {
    let self_ = self_.as_pointer();
    return {
        let __v: Value<std_reverse_iterator_int_ptr_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_int_ptr_::constructor_2(
            __v.as_pointer(),
            ({ array_end_26(LvalueRef::bind((self_).clone())) }),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn basic_string_construct_14(
    __return: Ptr<Vec<i8>>,
    first: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    last: std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
    > = Rc::new(RefCell::new(last));
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while ({
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                let mut __tmp_51 = {
                    ((( { std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer().read())
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_51));
                    (*__b0).push(0)
                })
            };
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_rbegin_15(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_52: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rbegin_17(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_53: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay()).to_last()) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_rend_16(
    self_: LvalueRef<Vec<i8>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<
                std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_54 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn basic_string_crend_19(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_55 = Rc::new(RefCell::new(RandomAccessIterator::Vec((self_ .decay())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rbegin_11(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_56 = Rc::new(RefCell::new(((*self_.upgrade().deref()) ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn vector_crbegin_13 ( self_: LvalueRef<Const<CxxVector<i32> >>, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_57 = Rc::new(RefCell::new(((*self_.upgrade().deref()) ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rend_12(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_58 = Rc::new(RefCell::new(((*self_.upgrade().deref()) ).begin() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl AdditionAssignment<isize , LvalueRef<Self >, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type AdditionAssignmentResult = LvalueRef<Self >; fn addition_assignment ( a: LvalueRef<Self >, b: LvalueRef<Const<isize >>, ) -> LvalueRef<Self > { let a = a.as_pointer(); let b = b.const_cast(); LvalueRef ::bind ( (( { Self :: operator_add_assign ( LvalueRef::bind((a ).clone()) , ( (b.read()) as isize ) , ) } ) ).as_pointer() ) } }
impl SubtractionAssignment<isize , LvalueRef<Self >, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionAssignmentResult = LvalueRef<Self >; fn subtraction_assignment ( a: LvalueRef<Self >, b: LvalueRef<Const<isize >>, ) -> LvalueRef<Self > { let a = a.as_pointer(); let b = b.const_cast(); LvalueRef ::bind ( (( { Self :: operator_sub_assign ( LvalueRef::bind((a ).clone()) , ( (b.read()) as isize ) , ) } ) ).as_pointer() ) } }
impl Addition<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type AdditionResult = Self ; fn addition ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { Self :: operator_add ( LvalueRef::bind((a ).clone()) , ( (b.read()) as isize ) , ) } ) ) ;
} }
impl Subtraction<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionResult = Self ; fn subtraction ( __return: Ptr< Self > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { Self :: operator_sub ( LvalueRef::bind((a ).clone()) , ( (b.read()) as isize ) , ) } ) ) ;
} }
impl Subtraction<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubtractionResult = isize ; fn subtraction ( __return: Ptr< isize > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_sub_7 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Subscripting<isize , LvalueRef<Const<Self >>, LvalueRef<Const<isize >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type SubscriptingResult = LvalueRef<i32 >; fn subscripting ( a: LvalueRef<Const<Self >>, b: LvalueRef<Const<isize >>, ) -> LvalueRef<i32 > { let a = a.const_cast(); let b = b.const_cast(); LvalueRef ::bind ( (( { Self :: operator_index ( LvalueRef::bind((a ).clone()) , ( (b.read()) as isize ) , ) } ) ).as_pointer() ) } }
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type IndirectionResult = LvalueRef<i32 >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<i32 > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl PrefixDecrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixDecrementResult = LvalueRef<Self >; fn prefix_decrement ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_dec_10 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixDecrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixDecrementResult = Self ; fn postfix_decrement ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_dec_11 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_0 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_ne_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_lt_3 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl GreaterThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type GreaterResult = bool ; fn greater ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_gt_4 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl LessEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type LessEqualResult = bool ; fn less_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_le_5 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl GreaterEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type GreaterEqualResult = bool ; fn greater_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_ge_6 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<()> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn construct ( __return: Ptr< Self > , __args: () ) { let () = __args; std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_1(__return.clone()) ;
} }
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
