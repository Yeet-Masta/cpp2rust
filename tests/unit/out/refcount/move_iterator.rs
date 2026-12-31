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
pub struct std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<Vec<i8>>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((( container ) ).clone() ); } pub fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((this .with(|__s| __s . container_ .clone()) ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }pub fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Vec<i8>>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_rvalue(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<Vec<i8> > { let this = this.const_cast(); return RvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , base_) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_index ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> RvalueRef<Vec<i8> > { let this = this.const_cast(); return RvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((n ))); Subscripting::subscripting((field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { let this = this.as_pointer(); let mut old : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ = (( * this .upgrade().deref() ) ).clone() ;
;
;
PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return old ;
} pub fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add ( this: LvalueRef<Const<Self>> , mut n : isize , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { let this = this.const_cast(); { temporary!(__tmp_0: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_0, {let __n: Value<isize> = Rc::new(RefCell::new((n ))); Addition::addition((__tmp_0.as_pointer()), (field_ptr!(this , base_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new((n ))); AdditionAssignment::addition_assignment((field_ptr!(this , base_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = RandomAccessIterator<Vec<i8>> ; type Reference = RvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_rvalue(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let this = this.const_cast(); return RvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , base_) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_9 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { let this = this.as_pointer(); let mut old : std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ = (( * this .upgrade().deref() ) ).clone() ;
;
;
PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return old ;
} }
impl IteratorTraits for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type DifferenceType = isize ; type ValueType = std_unique_ptr_int__std_default_delete_int__ ; type Pointer = RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> ; type Reference = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_basic_string_char___false_,
}
impl std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std___cpp2rust_list_iterator_std_basic_string_char___false_,
    ) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return RvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_deref(
                    LvalueRef::bind(field_ptr!(this, base_)),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>
    {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(field_ptr!(this, base_)),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
        let this = this.as_pointer();
        let mut old : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ = (( * this .upgrade().deref() ) ).clone() ;
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_inc_6(
            LvalueRef::bind(field_ptr!(this, base_)),
        );
        return old;
    }
    pub fn operator_dec_11(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>
    {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_std_basic_string_char___false_::operator_dec_8(
            LvalueRef::bind(field_ptr!(this, base_)),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = std___cpp2rust_list_iterator_std_basic_string_char___false_;
    type Reference = RvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_1, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((a ).clone()) , __tmp_1.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_2, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((b ).clone()) , __tmp_2.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_eq_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_3: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_3, ( { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((a ).clone()) , __tmp_3.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_4, ( { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((b ).clone()) , __tmp_4.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_eq_3(
    a: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
    b: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({
                        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_4(
                LvalueRef::bind(__tmp_5.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        })
    };
}
pub fn operator_ne_5(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! ( ( Cpp17EqualityComparable::is_equal((temporary!(__tmp_7, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_8, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((b ).clone()) , __tmp_8.as_pointer() , ) } ) )).bind_lvalue_const()) ) )
    };
}
pub fn operator_ne_6(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_9: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ! ( ( Cpp17EqualityComparable::is_equal((temporary!(__tmp_9, ( { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((a ).clone()) , __tmp_9.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_10, ( { std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((b ).clone()) , __tmp_10.as_pointer() , ) } ) )).bind_lvalue_const()) ) )
    };
}
pub fn operator_ne_7(
    a: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
    b: LvalueRef<
        Const<std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_11: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(
                    ({
                        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_12 = Rc::new(RefCell::new(
                    ({
                        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::base ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_4(
                LvalueRef::bind(__tmp_11.as_pointer()),
                LvalueRef::bind(__tmp_12.as_pointer()),
            )
        })
    };
}
pub fn operator_lt_8(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_13: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        LessThanComparable::is_less((temporary!(__tmp_13, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((a ).clone()) , __tmp_13.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_14, ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((b ).clone()) , __tmp_14.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_sub_9(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_16: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_16,
                ({
                    std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((a ).clone()) , __tmp_16.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_18,
                ({
                    std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::base ( LvalueRef::bind((b ).clone()) , __tmp_18.as_pointer() , )
                })
            ),
        ) {
            (__tmp_15, __tmp_17) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_15).clone()).bind_lvalue_const(),
                    ((__tmp_17).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
pub fn operator_sub_10(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_20: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_20,
                ({
                    std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((a ).clone()) , __tmp_20.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_22,
                ({
                    std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::base ( LvalueRef::bind((b ).clone()) , __tmp_22.as_pointer() , )
                })
            ),
        ) {
            (__tmp_19, __tmp_21) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_19).clone()).bind_lvalue_const(),
                    ((__tmp_21).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}pub fn make_move_iterator_11 ( it : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____{
    let it = it.as_pointer();
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_23, Constructor::construct((__tmp_23.as_pointer()), (((it ).clone()).bind_rvalue(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn make_move_iterator_12 ( it : ParameterObject<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > , ) -> std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______{
    let it = it.as_pointer();
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_24, Constructor::construct((__tmp_24.as_pointer()), (((it ).clone()).bind_rvalue(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn make_move_iterator_13(
    mut it: std___cpp2rust_list_iterator_std_basic_string_char___false_,
) -> std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    return {
        let __v: Value<
            std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__,
        > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__::constructor_2(__v.as_pointer(), (it ).clone() ) ;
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_std_basic_string_char__ as ZeroInitialization>::zero_init(
                ),
            );
            std___cpp2rust_list_node_std_basic_string_char__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_basic_string_char__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    ) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__> for std___cpp2rust_list_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(offset_of_field!(
                std___cpp2rust_list_node_std_basic_string_char__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_list_node_std_basic_string_char__ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_std_basic_string_char___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.previous.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(other.with(|__s| __s.__link_.clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<Vec<i8>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        });
        {
            temporary!(__tmp_25: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(( { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , )
            })
        };
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field_ref!(
                (this
                    .with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()))
                .map_non_null(|__p| __p
                    .derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                        offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__, __base)
                    )),
                value
            )
            .as_pointer(),
        );
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__>(
                            offset_of_field!(
                                std___cpp2rust_list_node_std_basic_string_char__,
                                __base
                            ),
                        )
                    }),
                )
            });
            link = (next).clone();
        }
        ({
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__reset(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    fn __delete(
        this: LvalueRef<Self>,
        mut node: Ptr<std___cpp2rust_list_node_std_basic_string_char__>,
    ) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_15(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this.with(|__s| __s.end_.clone()), next).write(this.with(|__s| __s.end_.clone()));
        field!(this.with(|__s| __s.end_.clone()), previous)
            .write(this.with(|__s| __s.end_.clone()));
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_class_std_basic_string_char__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_basic_string_char___true_,
        mut first: Ptr<Vec<i8>>,
        mut last: Ptr<Vec<i8>>,
    ) -> std___cpp2rust_list_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (( { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_14(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this.clone()),
            )
        });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn operator_eq_16(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_17(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: LvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
pub fn construct_and_compare_18() {
    object!(mut a, (CxxVector<Vec<i8>>), |a| {
        temporary!(__tmp_26: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (a),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_26 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"yy")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"zzz")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(it, (std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ ), |it| { temporary!(__tmp_27: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____::constructor_2(it.clone(), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new((a ).begin() )))) )  });
    let s : Value<Vec<i8> > = Rc::new(RefCell::new((( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_deref ( LvalueRef::bind(it .as_pointer() ) , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )) ;
    let _dtor_s = DestroyGuard::new(&s);
    std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_inc_9 ( LvalueRef::bind(it .as_pointer() ) , ) ;
    object!(mut b, (CxxVector<Vec<i8>>), |b| {
        temporary!(__tmp_29: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::construct_range(
            (b),
            ((Rc::new(RefCell::new(
                ({
                    temporary!(__tmp_28, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_28.as_pointer()),
                            (temporary!(__tmp_29 = Rc::new(RefCell::new((a).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    make_move_iterator_11(ParameterObject::bind(__tmp_28.as_pointer()))
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({
                    temporary!(__tmp_30 = Rc::new(RefCell::new((a).end())));
                    make_move_iterator_11(ParameterObject::bind(__tmp_30.as_pointer()))
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
            (),
        )
    });
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes((&(*s.borrow()))))
                                        });
                                        libcc2rs::cout()
                                    },
                                    { (((b).size()) as u64) },
                                ) {
                                    (__tmp_36, mut __tmp_37) => {
                                        __tmp_36.with_mut(|__v: &mut Stream| __v.put((__tmp_37)));
                                        (__tmp_36).clone()
                                    }
                                },
                                { (*(b).element((1_usize)).upgrade().deref()).clone() },
                            ) {
                                (__tmp_35, mut __tmp_38) => {
                                    __tmp_35.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_38)))
                                    });
                                    (__tmp_35).clone()
                                }
                            },
                            { ((*(a).element((0_usize)).upgrade().deref()).len() <= 1) },
                        ) {
                            (__tmp_34, mut __tmp_39) => {
                                __tmp_34.with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
                                (__tmp_34).clone()
                            }
                        },
                        { (((*(a).element((2_usize)).upgrade().deref()).len() - 1) as u64) },
                    ) {
                        (__tmp_33, mut __tmp_40) => {
                            __tmp_33.with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                            (__tmp_33).clone()
                        }
                    },
                    {
                        ({
                            temporary!(
                                __tmp_42 = Rc::new(RefCell::new(
                                    ({
                                        temporary!(__tmp_43, {
                                            let __n: Value<isize> =
                                                Rc::new(RefCell::new((1_isize)));
                                            Addition::addition(
                                                (__tmp_43.as_pointer()),
                                                (temporary!(
                                                    __tmp_44 = Rc::new(RefCell::new((a).begin()))
                                                ))
                                                .bind_lvalue_const(),
                                                __n.as_pointer().bind_lvalue_const(),
                                            )
                                        });
                                        make_move_iterator_11(ParameterObject::bind(
                                            __tmp_43.as_pointer(),
                                        ))
                                    })
                                ))
                            );
                            operator_eq_1(
                                LvalueRef::bind(it.as_pointer()),
                                LvalueRef::bind(__tmp_42.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_32, mut __tmp_41) => {
                        __tmp_32.with_mut(|__v: &mut Stream| __v.put((__tmp_41)));
                        (__tmp_32).clone()
                    }
                },
                {
                    ( ( ((( * Indirection::indirection((temporary!(__tmp_46, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , __tmp_46.as_pointer() , ) )).bind_lvalue_const()).as_pointer() .upgrade().deref() ) ).len() - 1) ) as u64 )
                },
            ) {
                (__tmp_31, mut __tmp_45) => {
                    __tmp_31.with_mut(|__v: &mut Stream| __v.put((__tmp_45)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ construct_and_compare_18() });
    object!(
        mut v,
        (CxxVector<std_unique_ptr_int__std_default_delete_int__>),
        |v| CxxVector::construct((v), ())
    );
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 4) {
            'for_body: {
                {
                    temporary!(__tmp_47: Value<std_unique_ptr_int__std_default_delete_int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (&mut v),
                        (temporary!(
                            __tmp_47,
                            ({
                                make_unique_17(
                                    __tmp_47.as_pointer(),
                                    LvalueRef::bind(i.as_pointer()),
                                )
                            })
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            (*i.borrow_mut()).postfix_inc();
        }
    }
    object!(
        mut w,
        (CxxVector<std_unique_ptr_int__std_default_delete_int__>),
        |w| {
            temporary!(__tmp_48: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_49: Value<RandomAccessIterator<std_unique_ptr_int__std_default_delete_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::construct_range(
                (w),
                ((Rc::new(RefCell::new(
                    ({
                        temporary!(__tmp_48 = Rc::new(RefCell::new((v).begin())));
                        make_move_iterator_12(ParameterObject::bind(__tmp_48.as_pointer()))
                    }),
                )))
                .as_pointer())
                .bind_parameter_object(),
                ((Rc::new(RefCell::new(
                    ({
                        temporary!(__tmp_49 = Rc::new(RefCell::new((v).end())));
                        make_move_iterator_12(ParameterObject::bind(__tmp_49.as_pointer()))
                    }),
                )))
                .as_pointer())
                .bind_parameter_object(),
                (),
            )
        }
    );
    {
        match (
            match (
                {
                    let mut __tmp_52 = { (((w).size()) as u64) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_52)));
                    libcc2rs::cout()
                },
                {
                    (({
                        std_unique_ptr_int__std_default_delete_int__::operator_deref(
                            LvalueRef::bind((w).element((3_usize))),
                        )
                    })
                    .as_pointer()
                    .read())
                },
            ) {
                (__tmp_51, mut __tmp_53) => {
                    __tmp_51.with_mut(|__v: &mut Stream| __v.put((__tmp_53)));
                    (__tmp_51).clone()
                }
            },
            {
                ({
                    operator_eq_16(
                        LvalueRef::bind((v).element((0_usize))),
                        Ptr::<()>::null().to_any(),
                    )
                })
            },
        ) {
            (__tmp_50, mut __tmp_54) => {
                __tmp_50.with_mut(|__v: &mut Stream| __v.put((__tmp_54)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(
        l,
        (std_list_std_basic_string_char___std_allocator_std_basic_string_char___),
        |l| {
            temporary!(__tmp_56: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_55: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_list_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_6(
                l.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_55 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_56 = Rc::new(RefCell::new(Box::<[_]>::from([
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"aa")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"bb")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"cc")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay()),
                        3
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_57 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    object!(d, (CxxVector<Vec<i8>>), |d| CxxVector::construct(
        (d.clone()),
        ()
    ));
    CxxVector::reserve((d.as_pointer()).bind_lvalue(), (5_usize));
    {
        temporary!(__tmp_58: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators((d .as_pointer() ).bind_lvalue(), (temporary!(__tmp_58, Constructor::construct((__tmp_58.as_pointer()), ((({ Rc::new(RefCell::new(((*d.borrow()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(( { make_move_iterator_13 ( ( { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(l .as_pointer() ) , ) } ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { make_move_iterator_13 ( ( { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(l .as_pointer() ) , ) } ) , ) } ) ))).as_pointer()).bind_parameter_object())
    };
    {
        temporary!(__tmp_59: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::assign_iterators(
            (d.as_pointer()).bind_lvalue(),
            ((Rc::new(RefCell::new(
                ({
                    temporary!(__tmp_59 = Rc::new(RefCell::new((*d.borrow()).begin())));
                    make_move_iterator_11(ParameterObject::bind(__tmp_59.as_pointer()))
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({
                    temporary!(__tmp_60 = Rc::new(RefCell::new((*d.borrow()).begin())));
                    make_move_iterator_11(ParameterObject::bind(__tmp_60.as_pointer()))
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    ({
        copy_19(
            ({
                make_move_iterator_13(
                    ({
                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(l .as_pointer() ) , )
                    }),
                )
            }),
            ({
                make_move_iterator_13(
                    ({
                        std_list_std_basic_string_char___std_allocator_std_basic_string_char___::end_22 ( LvalueRef::bind(l .as_pointer() ) , )
                    }),
                )
            }),
            ({ back_inserter_0(LvalueRef::bind(d.as_pointer())) }),
        )
    });
    {
        match (
            {
                let mut __tmp_62 = { (((*d.borrow()).size()) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_62)));
                libcc2rs::cout()
            },
            {
                ((*(( { std_list_std_basic_string_char___std_allocator_std_basic_string_char___::front_36 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).len() <= 1
            },
        ) {
            (__tmp_61, mut __tmp_63) => {
                __tmp_61.with_mut(|__v: &mut Stream| __v.put((__tmp_63)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(mut s, (CxxVector<Vec<i8>>), |s| {
        temporary!(__tmp_64: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (s),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_64 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"p")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"r")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    let b : Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = { temporary!(__tmp_65: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_65 = Rc::new(RefCell::new((s ).begin() ))); make_move_iterator_11 ( ParameterObject::bind(__tmp_65.as_pointer()) , ) } ) )) } ;
    let e : Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = { temporary!(__tmp_66: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Rc::new(RefCell::new(( { temporary!(__tmp_66 = Rc::new(RefCell::new((s ).end() ))); make_move_iterator_11 ( ParameterObject::bind(__tmp_66.as_pointer()) , ) } ) )) } ;
    {
        temporary!(__tmp_75: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        match (
                            {
                                let mut __tmp_71 = {
                                    (({
                                        operator_sub_9(
                                            LvalueRef::bind(e.as_pointer()),
                                            LvalueRef::bind(b.as_pointer()),
                                        )
                                    }) as i64)
                                };
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
                                libcc2rs::cout()
                            },
                            {
                                ({
                                    operator_lt_8(
                                        LvalueRef::bind(b.as_pointer()),
                                        LvalueRef::bind(e.as_pointer()),
                                    )
                                })
                            },
                        ) {
                            (__tmp_70, mut __tmp_72) => {
                                __tmp_70.with_mut(|__v: &mut Stream| __v.put((__tmp_72)));
                                (__tmp_70).clone()
                            }
                        },
                        {
                            ({
                                operator_ne_5(
                                    LvalueRef::bind(b.as_pointer()),
                                    LvalueRef::bind(e.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_69, mut __tmp_73) => {
                            __tmp_69.with_mut(|__v: &mut Stream| __v.put((__tmp_73)));
                            (__tmp_69).clone()
                        }
                    },
                    {
                        ( ( ((( * Indirection::indirection((temporary!(__tmp_75, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(b .as_pointer() ) , __tmp_75.as_pointer() , ) )).bind_lvalue_const()).as_pointer() .upgrade().deref() ) ).len() - 1) ) as u64 )
                    },
                ) {
                    (__tmp_68, mut __tmp_74) => {
                        __tmp_68.with_mut(|__v: &mut Stream| __v.put((__tmp_74)));
                        (__tmp_68).clone()
                    }
                },
                {
                    ( ( ((( * Indirection::indirection((temporary!(__tmp_77, std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_78 = Rc::new(RefCell::new(( ( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_add ( LvalueRef::bind(b .as_pointer() ) , 1_isize , ) } ) ) )))) , __tmp_77.as_pointer() , ) )).bind_lvalue_const()).as_pointer() .upgrade().deref() ) ).len() - 1) ) as u64 )
                },
            ) {
                (__tmp_67, mut __tmp_76) => {
                    __tmp_67.with_mut(|__v: &mut Stream| __v.put((__tmp_76)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(t, (Vec<i8>), |t| {
        temporary!(__tmp_79: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_79 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"=")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            accumulate_20(
                t.clone(),
                { (*b.borrow()).clone() },
                { (*e.borrow()).clone() },
                ParameterObject::bind(__tmp_79.as_pointer()),
                {
                    FnPtr::<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, RvalueRef<Vec<i8>>)>::new(
                        |__return: Ptr<Vec<i8>>,
                         a: ParameterObject<Vec<i8>>,
                         x: RvalueRef<Vec<i8>>| {
                            {
                                let a = a.as_pointer();
                                let x = x.as_pointer();
                                __return.write({
                                    let mut __s = ({ (*a.upgrade().deref()).clone() });
                                    __s.append_chars((*x.upgrade().deref()).chars());
                                    __s
                                });
                                return;
                            }
                        },
                    )
                },
            )
        })
    });
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*t.borrow())))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let u : Value<Vec<i8> > = Rc::new(RefCell::new((( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_index ( LvalueRef::bind(b .as_pointer() ) , 2_isize , ) } ) ).as_pointer().with_mut(|__v: &mut Vec<i8>| __v.take_chars()) )) ;
    let _dtor_u = DestroyGuard::new(&u);
    {
        match (
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*u.borrow())))));
                libcc2rs::cout()
            },
            { (((*(s).element((2_usize)).upgrade().deref()).len() - 1) as u64) },
        ) {
            (__tmp_80, mut __tmp_81) => {
                __tmp_80.with_mut(|__v: &mut Stream| __v.put((__tmp_81)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}pub fn copy_19 ( first : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ , last : std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ , out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let first: Value<
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__,
    > = Rc::new(RefCell::new(last));
    let out : Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ >  = Rc::new(RefCell::new(out)) ;
    'loop_: while ({
        operator_ne_7(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( (( { std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer() ) , ) ;
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ :: operator_inc_9 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return (*out.borrow()).clone();
}
pub fn accumulate_20(
    __return: Ptr<Vec<i8>>,
    first : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    last : std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____,
    init: ParameterObject<Vec<i8>>,
    op: FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, RvalueRef<Vec<i8>>)>,
) {
    let init = init.as_pointer();
    let first : Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ >  = Rc::new(RefCell::new(last)) ;
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, RvalueRef<Vec<i8>>)>> =
        Rc::new(RefCell::new(op));
    'loop_: while ({
        operator_ne_5(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                temporary!(__tmp_83: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_82: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init .write( (temporary!(__tmp_82, ( { temporary!(__tmp_83 = Rc::new(RefCell::new(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ))); (*op.borrow()) .call ( __tmp_82.as_pointer() , ParameterObject::bind(__tmp_83.as_pointer()) , RvalueRef ::bind ( (( { std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).as_pointer() ) , ) } ) ) ).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
                }
            };
        }
        std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ :: operator_inc_9 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_int__std_default_delete_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type IndirectionResult = RvalueRef<Vec<i8> >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<Vec<i8> > { let a = a.const_cast(); RvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_9 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type IndirectionResult = RvalueRef<std_unique_ptr_int__std_default_delete_int__ >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> RvalueRef<std_unique_ptr_int__std_default_delete_int__ > { let a = a.const_cast(); RvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_9 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type IndirectionResult = RvalueRef<Vec<i8>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> RvalueRef<Vec<i8>> {
        let a = a.const_cast();
        RvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_9(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_10(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_ne_5 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_2 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_ne_6 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_ne_7(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_std_basic_string_char__ptr__std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_move_iterator___gnu_cxx___normal_iterator_std_unique_ptr_int__std_default_delete_int___ptr__std_vector_std_unique_ptr_int__std_default_delete_int____std_allocator_std_unique_ptr_int__std_default_delete_int______ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std_move_iterator_std___cpp2rust_list_iterator_std_basic_string_char___false__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    type IndirectionResult = LvalueRef<Vec<i8>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_list_iterator_std_basic_string_char___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
