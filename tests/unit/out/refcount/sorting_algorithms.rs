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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_compare_three_way {}
impl std_compare_three_way {
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
        u_: LvalueRef<Vec<i8>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return StrongOrdering::from(
                (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
        u_: LvalueRef<i32>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(t_.read()), &(u_.read())));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<Vec<i8>>>,
}
impl std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((( container ) ).clone() ); } pub fn operator_assign_2 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); let value = value.const_cast(); CxxVector::push_back((this .with(|__s| __s . container_ .clone()) ).bind_lvalue(), ((value ).clone()).bind_lvalue_const()) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > { let this = this.as_pointer(); return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { type DifferenceType = isize ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i32>>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (this.with(|__s| __s.container_.clone())).bind_lvalue(),
            (value.read()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = isize;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}pub fn back_inserter_0 ( container: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1(__v.as_pointer(), LvalueRef::bind((container ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn back_inserter_1(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<Vec<i8>>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let base = base.as_pointer(); Constructor::construct((field_ptr!(this, base_)), (((base ).clone()).bind_lvalue_const(),)) ;
} pub fn base ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); Constructor::construct((__return.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); object!(position, (RandomAccessIterator<Vec<i8>> ), |position| Constructor::construct((position.clone()), ((field_ptr!(this , base_) ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((position .as_pointer() ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (Indirection::indirection((position .as_pointer() ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.as_pointer(); PrefixDecrement::prefix_decrement((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , base_) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > { let this = this.as_pointer(); {let __n: Value<isize> = Rc::new(RefCell::new((n ))); SubtractionAssignment::subtraction_assignment((field_ptr!(this , base_) ).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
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
    }    pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }    pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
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
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, ( { std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_1, ( { std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_2, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_2.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_3, ( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_3.as_pointer() , ) } ) )).bind_lvalue_const())
    };
}
pub fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_5,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_7,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , )
                })
            ),
        ) {
            (__tmp_4, __tmp_6) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_4).clone()).bind_lvalue_const(),
                    ((__tmp_6).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
pub fn operator_sub_5(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(
                __tmp_9,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_9.as_pointer() , )
                })
            ),
            temporary!(
                __tmp_11,
                ({
                    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_11.as_pointer() , )
                })
            ),
        ) {
            (__tmp_8, __tmp_10) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((__tmp_8).clone()).bind_lvalue_const(),
                    ((__tmp_10).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_int_ {}
impl std_hash_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut value: i32) -> usize {
        let this = this.const_cast();
        return (value as usize);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_equal_to_void_ {}
impl std_equal_to_void_ {
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<i8>>,
        b: LvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
    pub fn operator_call_1_const_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ (a.read()) } == { (b.read()) });
    }
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } == { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_void_ {}
impl std_less_void_ {
    pub fn operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Vec<i8>>,
        b: LvalueRef<Vec<i8>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
                )
            }),
        );
    }
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i64>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ((*value.upgrade().deref()) ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_int__long_ {}
impl std___cpp2rust_key_of_map_int__long_ {
    pub fn key(value: LvalueRef<Const<(Value<i32>, Value<i64>)>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((*value.upgrade().deref()).0.as_pointer());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>::null() ) ;
{ let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = this .with(|__s| __s . __node_ .clone()) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >, ) { let other = other.as_pointer(); field!(this, __node_).write(other.with(|__s| __s . __node_ .clone()) ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ > { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = other.with(|__s| __s . __node_ .clone()) ;
;
;
field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ) ;
this .with(|__s| __s . __node_ .clone()) .delete() ;
field!(this , __node_) .write( (node ).clone() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); this .with(|__s| __s . __node_ .clone()) .delete() ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(8)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_int__long___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long___ { position : <std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_int__long____std_pair_const_int__long__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_hash_link {
    fn default() -> Self {
        {
            std___cpp2rust_hash_link {
                next: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<Vec<i8>>, Value<i64>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct((field_ptr!(this, value)), (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: LvalueRef<Const<Vec<i8> >>, ) { let key = key.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((((*key.upgrade().deref()) ) ).clone() ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i64 ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i64>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ {  fn upcast(__p: Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > ) -> Ptr< std___cpp2rust_hash_link >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__> for std___cpp2rust_hash_link {  fn downcast(__p: Ptr< std___cpp2rust_hash_link > ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) } }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write(((*_a0.upgrade().deref()) . __base ).clone() ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); Constructor::construct((field_ptr!(this, value)), ((field_ptr!(_a0 , value) ).bind_rvalue(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<(Value<i32>, Value<i64>)>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        Constructor::construct(
            (field_ptr!(this, value)),
            (((args).clone()).bind_lvalue_const(),),
        );
    }
}
impl std___cpp2rust_hash_node_std_pair_const_int__long__ {
    pub fn constructor_2_2(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_mapped,
        key: LvalueRef<Const<i32>>,
    ) {
        let key = key.const_cast();
        field!(this, __base).write(<std___cpp2rust_hash_link>::default());
        field!(this, code).write(0_usize);
        {
            ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write((key.read()));
            ((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(0_i64);
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_hash_node_std_pair_const_int__long__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(16)]
    pub value: (Value<i32>, Value<i64>),
}
impl Upcast<std___cpp2rust_hash_link> for std___cpp2rust_hash_node_std_pair_const_int__long__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__>,
    ) -> Ptr<std___cpp2rust_hash_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_hash_node_std_pair_const_int__long__> for std___cpp2rust_hash_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_hash_link>,
    ) -> Ptr<std___cpp2rust_hash_node_std_pair_const_int__long__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
            )
        })
    }
}
pub fn __cpp2rust_next_bucket_count_6(mut n: usize) -> usize {
    if (n < 14_usize) {
        return (({
            let __idx0 = (n) as usize;
            small_7.with(|rc| rc.borrow()[__idx0])
        }) as usize);
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div((::std::mem::size_of::<u32>() as usize));
    let mut first: usize = 0_usize;
    'loop_: while (count > 0_usize) {
        let mut half: usize = (count).wrapping_div(2_usize);
        if ((({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_8.with(|rc| rc.borrow()[__idx0])
        }) as usize)
            < n)
        {
            first = { (first).wrapping_add((half).wrapping_add(1_usize)) };
            count = { (count).wrapping_sub((half).wrapping_add(1_usize)) };
        } else {
            count = half;
        }
    }
    return if (first
        < (::std::mem::size_of::<[u32; 239]>() as usize)
            .wrapping_div((::std::mem::size_of::<u32>() as usize)))
    {
        (({
            let __idx0 = (first) as usize;
            primes_8.with(|rc| rc.borrow()[__idx0])
        }) as usize)
    } else {
        (n | 1_usize)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i64>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) , value) ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i64>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i64>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i64>) > { let this = this.const_cast(); return ( field_ptr!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) , value) ) ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i64>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i64>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i64>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i64>)> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
                )
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_> {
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
    ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i64>);
    type Pointer = Ptr<(Value<i32>, Value<i64>)>;
    type Reference = LvalueRef<(Value<i32>, Value<i64>)>;
    type IteratorCategory = ForwardIteratorTag;
}
impl Default for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn default() -> Self {
        {
            std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
                __link_: Ptr::<std___cpp2rust_hash_link>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_hash_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<i32>, Value<i64>)> {
        let this = this.const_cast();
        return (field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(
                    offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base),
                )
            }),
            value
        ));
    }
}
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ {
    type DifferenceType = isize;
    type ValueType = (Value<i32>, Value<i64>);
    type Pointer = Ptr<(Value<i32>, Value<i64>)>;
    type Reference = LvalueRef<Const<(Value<i32>, Value<i64>)>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_9(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: StringHash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_void_,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<StringHash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write((*hash.upgrade().deref()) ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__find_72_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , { StringHash::hash((&(*key.upgrade().deref()) ))  } , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_6 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
{ let __p = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_
{
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_hash_link>,
    #[offset(8)]
    #[byte_size(8)]
    buckets_: Ptr<Ptr<std___cpp2rust_hash_link>>,
    #[offset(16)]
    bucket_count_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    max_load_factor_: f32,
    #[offset(40)]
    next_resize_: usize,
    #[offset(48)]
    #[byte_size(1)]
    hash_: std_hash_int_,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_void_,
}
impl std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { pub  fn constructor_1(this: Ptr<Self>, mut buckets: usize , hash: LvalueRef<Const<std_hash_int_ >>, equal: LvalueRef<Const<std_equal_to_void_ >>, ) { let hash = hash.const_cast(); let equal = equal.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) } ) , ) } ) ;
} pub  fn constructor_4(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} pub  fn constructor_5(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(other.with(|__s| __s . head_ .clone()) ); field!(this, buckets_).write(other.with(|__s| __s . buckets_ .clone()) ); field!(this, bucket_count_).write(other.with(|__s| __s . bucket_count_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(this, max_load_factor_).write(other.with(|__s| __s . max_load_factor_ ) ); field!(this, next_resize_).write(other.with(|__s| __s . next_resize_ ) ); field!(this, hash_).write(other.with(|__s| __s . hash_ ) ); field!(this, equal_).write(other.with(|__s| __s . equal_ ) ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} pub fn end_14 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . bucket_count_ ) , ) } ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} pub fn find_42 ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ { let this = this.const_cast(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___true_::constructor_2(__v.as_pointer(), (( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__find_72_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , (key.read()) , ) } ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (( { std___cpp2rust_key_of_map_int__long_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) , value) ) , ) } ) ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) .with(|__s| __s . code ) ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize = ( { __cpp2rust_next_bucket_count_6 ( n , ) } ) ;
;
;
if ( n != 0_usize ) { field!(this , next_resize_) .write( ( ( ( ( count as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} return count ;
} fn __grow ( this: LvalueRef<Self> , mut n : usize , ) { let this = this.as_pointer(); if ( ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) <= this .with(|__s| __s . next_resize_ ) ) { ;
return ;
;
} let mut size : usize = ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) ;
;
;
if ( ( this .with(|__s| __s . next_resize_ ) == 0_usize ) ) && ( ( size < 11_usize ) ) { size = 11_usize ;
} let mut needed : f64 = ( ( size as f64 ) / ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ;
;
;
if ( needed >= ( this .with(|__s| __s . bucket_count_ ) as f64 ) ) { let mut count : usize = ( ( needed as usize ) ) . wrapping_add ( 1_usize ) ;
;
;
if ( count < ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ) { count = ( this .with(|__s| __s . bucket_count_ ) ) . wrapping_mul ( 2_usize ) ;
} ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__rehash ( LvalueRef::bind(this.clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) } ) , ) } ) ;
} else { field!(this , next_resize_) .write( ( ( ( ( this .with(|__s| __s . bucket_count_ ) as f64 ) * ( this .with(|__s| __s . max_load_factor_ ) as f64 ) ) ) as usize ) ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > , mut code : usize , ) -> std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ { let this = this.as_pointer(); { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) } ) ;
field!(node , code) .write( code ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) , ) } ) ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_int__long___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() ) { field!(link , next) .write( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ) ;
field!(( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ) ;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( (link ).clone() ) ;
if ! ( ( link .with(|__s| __s . next .clone()) ).is_null() ) { elem!(this .with(|__s| __s . buckets_ .clone()) , ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , link .with(|__s| __s . next .clone()) , ) } ) ) .write( (link ).clone() ) ;
} elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( this .with(|__s| __s . head_ .clone()) ) ;
} fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } ) ;
;
;
{ ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) } ) ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if ( ( count != this .with(|__s| __s . bucket_count_ ) ) ) || ( ( this .with(|__s| __s . buckets_ .clone()) ).is_null() ) { this .with(|__s| __s . buckets_ .clone()) .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < count ) { 'for_body: { elem!(this .with(|__s| __s . buckets_ .clone()) , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) } ) ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = link .with(|__s| __s . next .clone()) ;
;
;
(link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) .delete() ;
link = (next ).clone() ;
} field!(this .with(|__s| __s . head_ .clone()) , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind(this.clone()) , other.with(|__s| __s . bucket_count_ ) , ) } ) ;
let mut last : Ptr< std___cpp2rust_hash_link > = this .with(|__s| __s . head_ .clone()) ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = other.with(|__s| __s . head_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__long__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_1_1(__p.clone(), LvalueRef::bind(field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) , value) )) ;
__p } ;
;
;
field!(node , code) .write( (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) .with(|__s| __s . code ) ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = link .with(|__s| __s . next .clone()) ;
} } field!(this , size_) .write( other.with(|__s| __s . size_ ) ) ;
field!(this , max_load_factor_) .write( other.with(|__s| __s . max_load_factor_ ) ) ;
field!(this , next_resize_) .write( other.with(|__s| __s . next_resize_ ) ) ;
} fn __find_72_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( this .with(|__s| __s . bucket_count_ ) ) ;
;
;
if ( ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = ( elem!(this .with(|__s| __s . buckets_ .clone()) , bucket ) .read() ) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && ( ({ ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) } )  } == { bucket  }) ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_int__long__, __base))) ;
;
;
if ( ({ node .with(|__s| __s . code )  } == { code  }) ) && ( ( { std_equal_to_void_ :: operator_call_1_const_int_ref_const_int_ref ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__key ( (link ).clone() , ) } ) ).const_cast() ) , ) } ) ) { return node ;
} link = link .with(|__s| __s . next .clone()) ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_int__long__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . buckets_ .clone()) .delete() ;
this .with(|__s| __s . head_ .clone()) .delete() ;
} }
impl CopyAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__destroy ( LvalueRef::bind(this.clone()) , ) } ) ;
field!(this , hash_) .write( other.with(|__s| __s . hash_ ) ) ;
field!(this , equal_) .write( other.with(|__s| __s . equal_ ) ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
field!(other, next_resize_) .write( 0_usize ) ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_7: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_8: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
    ])));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ , }
impl Upcast<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_> for std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ {  fn upcast(__p: Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ > ) -> Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___> for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_ > ) -> Ptr< std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___>(offset_of_field!(std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___, __base))) } }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ { pub fn operator_index_2 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<i64 > { let this = this.as_pointer(); let key = key.const_cast(); let mut code : usize = StringHash::hash((&(*key.upgrade().deref()) )) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__ > = ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__find_72_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { node = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } ;
( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_5(this: Ptr<Self>, mut __a0: usize , __a1: LvalueRef<Const<StringHash >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, ) { let __a1 = __a1.const_cast(); let __a2 = __a2.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::constructor_1(field_ptr!(this, __base), __a0 , LvalueRef::bind((__a1 ).clone() ), LvalueRef::bind((__a2 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ , }
impl Upcast<std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_> for std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ {  fn upcast(__p: Ptr< std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ > ) -> Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___> for std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ {  fn downcast(__p: Ptr< std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_ > ) -> Ptr< std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___>(offset_of_field!(std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___, __base))) } }
impl std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ { pub fn operator_index_2 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> LvalueRef<i64 > { let this = this.as_pointer(); let key = key.const_cast(); let mut code : usize = ( { std_hash_int_ :: operator_call ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , hash_) ) , (key.read()) , ) } ) ;
;
;
let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_int__long__ > = ( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__find_72_int ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , code , ) } ) ;
;
;
if ( node ).is_null() { node = { let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_int__long__  as ZeroInitialization>::zero_init()); std___cpp2rust_hash_node_std_pair_const_int__long__::constructor_2_2(__p.clone(), <std___cpp2rust_mapped >::default() , LvalueRef::bind((key ).clone() )) ;
__p } ;
( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (node ).clone() , code , ) } ) ;
} return LvalueRef ::bind ( ((*node .upgrade().deref()) . value ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_4(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_5(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_5(this: Ptr<Self>, mut __a0: usize , __a1: LvalueRef<Const<std_hash_int_ >>, __a2: LvalueRef<Const<std_equal_to_void_ >>, ) { let __a1 = __a1.const_cast(); let __a2 = __a2.const_cast(); std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::constructor_1(field_ptr!(this, __base), __a0 , LvalueRef::bind((__a1 ).clone() ), LvalueRef::bind((__a2 ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__
{
    #[offset(0)]
    #[byte_size(8)]
    first_: RandomAccessIterator<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    last_: RandomAccessIterator<Vec<i8>>,
    #[offset(16)]
    #[byte_size(1)]
    pred_: std_equal_to_void_,
}
impl std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<Vec<i8>> >, last: ParameterObject<RandomAccessIterator<Vec<i8>> >, mut pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); Constructor::construct((field_ptr!(this, first_)), (((first ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, last_)), (((last ).clone()).bind_lvalue_const(),)) ;
field!(this, pred_).write(pred ); } pub fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<Vec<i8>>>, Value<RandomAccessIterator<Vec<i8>>>) > , first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); 'loop_: while true { 'for_body: { object!(it, (RandomAccessIterator<Vec<i8>> ), |it| Constructor::construct((it.clone()), (((first ).clone()).bind_lvalue_const(),)) ); ;
;
object!(pattern, (RandomAccessIterator<Vec<i8>> ), |pattern| Constructor::construct((pattern.clone()), ((field_ptr!(this , first_) ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((pattern .as_pointer() ).bind_lvalue_const(), (field_ptr!(this , last_) ).bind_lvalue_const()) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*it.borrow()) ).clone() })))) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((it .as_pointer() ).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { __return .write ( (Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} if ! ( ( { std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , pred_) ) , LvalueRef ::bind ( (Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((pattern .as_pointer() ).bind_lvalue_const())).as_pointer() ) , ) } ) ) { break ;
} PrefixIncrement::prefix_increment((it .as_pointer() ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((pattern .as_pointer() ).bind_lvalue()).as_pointer() ;
} } PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__
{
    #[offset(0)]
    #[byte_size(8)]
    first_: RandomAccessIterator<i32>,
    #[offset(8)]
    #[byte_size(8)]
    last_: RandomAccessIterator<i32>,
    #[offset(16)]
    #[byte_size(1)]
    pred_: std_equal_to_void_,
}
impl std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); Constructor::construct((field_ptr!(this, first_)), (((first ).clone()).bind_lvalue_const(),)) ;
Constructor::construct((field_ptr!(this, last_)), (((last ).clone()).bind_lvalue_const(),)) ;
field!(this, pred_).write(pred ); } pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<i32>>, Value<RandomAccessIterator<i32>>) > , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); 'loop_: while true { 'for_body: { object!(it, (RandomAccessIterator<i32> ), |it| Constructor::construct((it.clone()), (((first ).clone()).bind_lvalue_const(),)) ); ;
;
object!(pattern, (RandomAccessIterator<i32> ), |pattern| Constructor::construct((pattern.clone()), ((field_ptr!(this , first_) ).bind_lvalue_const(),)) ); ;
;
'loop_: while true { if Cpp17EqualityComparable::is_equal((pattern .as_pointer() ).bind_lvalue_const(), (field_ptr!(this , last_) ).bind_lvalue_const()) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*it.borrow()) ).clone() })))) ) ;
return ;
;
} if Cpp17EqualityComparable::is_equal((it .as_pointer() ).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { __return .write ( (Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} if ! ( ( { std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(field_ptr!(this , pred_) ) , LvalueRef ::bind ( (Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((pattern .as_pointer() ).bind_lvalue_const())).as_pointer() ) , ) } ) ) { break ;
} PrefixIncrement::prefix_increment((it .as_pointer() ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((pattern .as_pointer() ).bind_lvalue()).as_pointer() ;
} } PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { #[offset(0)] #[byte_size(8)] first_ : RandomAccessIterator<Vec<i8>> , #[offset(8)] size_ : isize , #[offset(16)] #[byte_size(56)] shifts_ : std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ , #[offset(72)] #[byte_size(1)] pred_ : std_equal_to_void_ , }
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<Vec<i8>> >, last: ParameterObject<RandomAccessIterator<Vec<i8>> >, hash: StringHash , pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); let hash : Value<StringHash >  = Rc::new(RefCell::new(hash)) ;
let pred : Value<std_equal_to_void_ >  = Rc::new(RefCell::new(pred)) ;
Constructor::construct((field_ptr!(this, first_)), (((first ).clone()).bind_lvalue_const(),)) ;
field!(this, size_).write({let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((last ).clone()).bind_lvalue_const(), ((first ).clone()).bind_lvalue_const()); __r.as_pointer().read()} ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_5(field_ptr!(this, shifts_), 0_usize , LvalueRef::bind(hash .as_pointer() ), LvalueRef::bind(pred .as_pointer() )) ;
field!(this, pred_).write((*pred.borrow()) ); { let mut i : isize = 0_isize ;
;
;
'loop_: while ( ( i + 1_isize ) < this .with(|__s| __s . size_ ) ) { 'for_body: { (( { std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___ :: operator_index_2 ( LvalueRef::bind(field_ptr!(this , shifts_) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting((field_ptr!(this , first_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) ).as_pointer() .write( ( ( ( this .with(|__s| __s . size_ ) - 1_isize ) - i ) as i64 ) ) ;
} i . prefix_inc () ;
} } } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 = _a0.const_cast(); Constructor::construct((field_ptr!(this, first_)), ((field_ptr!(_a0 , first_) ).bind_lvalue_const(),)) ;
field!(this, size_).write(_a0.with(|__s| __s . size_ ) ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_3(field_ptr!(this, shifts_), LvalueRef::bind(field_ptr!(_a0 , shifts_) )) ;
field!(this, pred_).write(_a0.with(|__s| __s . pred_ ) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 = _a0.as_pointer(); Constructor::construct((field_ptr!(this, first_)), ((field_ptr!(_a0 , first_) ).bind_rvalue(),)) ;
field!(this, size_).write({ (*_a0.upgrade().deref()) . size_  } ); std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long__std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___::constructor_4(field_ptr!(this, shifts_), RvalueRef::bind(field_ptr!(_a0 , shifts_) )) ;
field!(this, pred_).write({ (*_a0.upgrade().deref()) . pred_  } ); } pub fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<Vec<i8>>>, Value<RandomAccessIterator<Vec<i8>>>) > , first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); if ( this .with(|__s| __s . size_ ) == 0_isize ) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} 'loop_: while ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((last ).clone()).bind_lvalue_const(), ((first ).clone()).bind_lvalue_const()); __r.as_pointer().read()} >= this .with(|__s| __s . size_ ) ) { let mut i : isize = ( this .with(|__s| __s . size_ ) - 1_isize ) ;
;
;
'loop_: while ( { std_equal_to_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , pred_) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting((field_ptr!(this , first_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) { if ( i == 0_isize ) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); {let __n: Value<isize> = Rc::new(RefCell::new((this .with(|__s| __s . size_ ) ))); Addition::addition((__v.as_pointer()), ((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} i . prefix_dec () ;
} let shift : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::find_42 ( LvalueRef::bind(field_ptr!(field_ptr!(this , shifts_) , __base) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((( this .with(|__s| __s . size_ ) - 1_isize ) ))); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) )) ;
;
;
{let __n: Value<isize> = Rc::new(RefCell::new((( if { temporary!(__tmp_12: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_12 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____long___std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void___true_::end_14 ( LvalueRef::bind(field_ptr!(field_ptr!(this , shifts_) , __base) ) , ) } ) ))); operator_eq_9 ( LvalueRef ::bind ( shift .as_pointer() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , ) } ) } { ( this .with(|__s| __s . size_ ) as i64 ) } else { (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___true_ :: operator_arrow ( LvalueRef::bind(shift .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) } as isize ) ))); AdditionAssignment::addition_assignment(((first ).clone()).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
} __return .write ( (Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { #[offset(0)] #[byte_size(8)] first_ : RandomAccessIterator<i32> , #[offset(8)] size_ : isize , #[offset(16)] #[byte_size(56)] shifts_ : std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ , #[offset(72)] #[byte_size(1)] pred_ : std_equal_to_void_ , }
impl std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, hash: std_hash_int_ , pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); let hash : Value<std_hash_int_ >  = Rc::new(RefCell::new(hash)) ;
let pred : Value<std_equal_to_void_ >  = Rc::new(RefCell::new(pred)) ;
Constructor::construct((field_ptr!(this, first_)), (((first ).clone()).bind_lvalue_const(),)) ;
field!(this, size_).write({let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((last ).clone()).bind_lvalue_const(), ((first ).clone()).bind_lvalue_const()); __r.as_pointer().read()} ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_5(field_ptr!(this, shifts_), 0_usize , LvalueRef::bind(hash .as_pointer() ), LvalueRef::bind(pred .as_pointer() )) ;
field!(this, pred_).write((*pred.borrow()) ); { let mut i : isize = 0_isize ;
;
;
'loop_: while ( ( i + 1_isize ) < this .with(|__s| __s . size_ ) ) { 'for_body: { (( { std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___ :: operator_index_2 ( LvalueRef::bind(field_ptr!(this , shifts_) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting((field_ptr!(this , first_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) ).as_pointer() .write( ( ( ( this .with(|__s| __s . size_ ) - 1_isize ) - i ) as i64 ) ) ;
} i . prefix_inc () ;
} } } pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 = _a0.const_cast(); Constructor::construct((field_ptr!(this, first_)), ((field_ptr!(_a0 , first_) ).bind_lvalue_const(),)) ;
field!(this, size_).write(_a0.with(|__s| __s . size_ ) ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_3(field_ptr!(this, shifts_), LvalueRef::bind(field_ptr!(_a0 , shifts_) )) ;
field!(this, pred_).write(_a0.with(|__s| __s . pred_ ) ); } pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 = _a0.as_pointer(); Constructor::construct((field_ptr!(this, first_)), ((field_ptr!(_a0 , first_) ).bind_rvalue(),)) ;
field!(this, size_).write({ (*_a0.upgrade().deref()) . size_  } ); std_unordered_map_int__long__std_hash_int___std_equal_to_void___std_allocator_std_pair_const_int__long___::constructor_4(field_ptr!(this, shifts_), RvalueRef::bind(field_ptr!(_a0 , shifts_) )) ;
field!(this, pred_).write({ (*_a0.upgrade().deref()) . pred_  } ); } pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<i32>>, Value<RandomAccessIterator<i32>>) > , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); if ( this .with(|__s| __s . size_ ) == 0_isize ) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} 'loop_: while ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((last ).clone()).bind_lvalue_const(), ((first ).clone()).bind_lvalue_const()); __r.as_pointer().read()} >= this .with(|__s| __s . size_ ) ) { let mut i : isize = ( this .with(|__s| __s . size_ ) - 1_isize ) ;
;
;
'loop_: while ( { std_equal_to_void_ :: operator_call_1_int_ref_int_ref ( LvalueRef::bind(field_ptr!(this , pred_) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((i ))); Subscripting::subscripting((field_ptr!(this , first_) ).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) { if ( i == 0_isize ) { __return .write ( (Rc::new(RefCell::new(({ ((*first.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); {let __n: Value<isize> = Rc::new(RefCell::new((this .with(|__s| __s . size_ ) ))); Addition::addition((__v.as_pointer()), ((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) ) ;
return ;
;
} i . prefix_dec () ;
} let shift : Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ > = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::find_42 ( LvalueRef::bind(field_ptr!(field_ptr!(this , shifts_) , __base) ) , LvalueRef ::bind ( {let __n: Value<isize> = Rc::new(RefCell::new((( this .with(|__s| __s . size_ ) - 1_isize ) ))); Subscripting::subscripting(((first ).clone()).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ) , ) } ) )) ;
;
;
{let __n: Value<isize> = Rc::new(RefCell::new((( if { temporary!(__tmp_13: Value<std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_13 = Rc::new(RefCell::new(( { std___cpp2rust_hash_table_int__std_pair_const_int__long___std___cpp2rust_key_of_map_int__long___std_hash_int___std_equal_to_void___true_::end_14 ( LvalueRef::bind(field_ptr!(field_ptr!(this , shifts_) , __base) ) , ) } ) ))); operator_eq_10 ( LvalueRef ::bind ( shift .as_pointer() ) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , ) } ) } { ( this .with(|__s| __s . size_ ) as i64 ) } else { (*(( * ( { std___cpp2rust_hash_iterator_std_pair_const_int__long___true_ :: operator_arrow ( LvalueRef::bind(shift .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow()) } as isize ) ))); AdditionAssignment::addition_assignment(((first ).clone()).bind_lvalue(), __n.as_pointer().bind_lvalue_const()).as_pointer()} ;
} __return .write ( (Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() }))), Rc::new(RefCell::new(({ ((*last.upgrade().deref()) ).clone() })))) ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { #[offset(0)] #[byte_size(80)] searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<Vec<i8>> >, last: ParameterObject<RandomAccessIterator<Vec<i8>> >, hash: StringHash , mut pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); let hash : Value<StringHash >  = Rc::new(RefCell::new(hash)) ;
{ temporary!(__tmp_14: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_15: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(field_ptr!(this, searcher_), ParameterObject::bind(temporary!(__tmp_14, Constructor::construct((__tmp_14.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct((__tmp_15.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) )) , { (*hash.borrow())  }, pred ) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>, ) { let _a0 = _a0.const_cast(); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_3(field_ptr!(this, searcher_), LvalueRef::bind(field_ptr!(_a0 , searcher_) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >, ) { let _a0 = _a0.as_pointer(); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_4(field_ptr!(this, searcher_), RvalueRef::bind(field_ptr!(_a0 , searcher_) )) ;
} pub fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<Vec<i8>>>, Value<RandomAccessIterator<Vec<i8>>>) > , first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); { temporary!(__tmp_16: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_16, Constructor::construct((__tmp_16.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_17, Constructor::construct((__tmp_17.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(field_ptr!(this , searcher_) ) , __return.clone() , ParameterObject::bind(__tmp_16.as_pointer()) , ParameterObject::bind(__tmp_17.as_pointer()) , ) } ) } ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { #[offset(0)] #[byte_size(80)] searcher_ : std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ , }
impl std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ { pub  fn constructor_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<i32> >, last: ParameterObject<RandomAccessIterator<i32> >, mut hash: std_hash_int_ , mut pred: std_equal_to_void_ , ) { let first = first.as_pointer(); let last = last.as_pointer(); { temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(field_ptr!(this, searcher_), ParameterObject::bind(temporary!(__tmp_18, Constructor::construct((__tmp_18.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_19, Constructor::construct((__tmp_19.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) )) , hash , pred ) } ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>, ) { let _a0 = _a0.const_cast(); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_3(field_ptr!(this, searcher_), LvalueRef::bind(field_ptr!(_a0 , searcher_) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >, ) { let _a0 = _a0.as_pointer(); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_4(field_ptr!(this, searcher_), RvalueRef::bind(field_ptr!(_a0 , searcher_) )) ;
} pub fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( this: LvalueRef<Const<Self>> , __return: Ptr< (Value<RandomAccessIterator<i32>>, Value<RandomAccessIterator<i32>>) > , first : ParameterObject<RandomAccessIterator<i32> > , last : ParameterObject<RandomAccessIterator<i32> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.const_cast(); { temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_20, Constructor::construct((__tmp_20.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_21, Constructor::construct((__tmp_21.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_boyer_moore_horspool_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(field_ptr!(this , searcher_) ) , __return.clone() , ParameterObject::bind(__tmp_20.as_pointer()) , ParameterObject::bind(__tmp_21.as_pointer()) , ) } ) } ;
return ;
;
} }
pub fn P_11(x: LvalueRef<Const<bool>>) {
    let x = x.const_cast();
    {
        {
            let mut __tmp_22 = { (x.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn P_12(x: LvalueRef<Const<i64>>) {
    let x = x.const_cast();
    {
        {
            let mut __tmp_23 = { (x.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn P_13(x: LvalueRef<Const<Vec<i8>>>) {
    let x = x.const_cast();
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*x.upgrade().deref())))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn P_14(x: LvalueRef<Const<i32>>) {
    let x = x.const_cast();
    {
        {
            let mut __tmp_24 = { (x.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
}
pub fn show_15(c: LvalueRef<Const<CxxVector<Vec<i8>>>>) {
    let c = c.const_cast();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('[' as i8)));
    };
    {
        let __begin0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*x.upgrade().deref()))))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn show_16(c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = c.const_cast();
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('[' as i8)));
    };
    {
        let __begin0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).begin()));
        let __end0: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*c.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> =
                (Indirection::indirection((__begin0.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                {
                    let mut __tmp_25 = { (x.read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
}
pub fn run_17(values: LvalueRef<Const<CxxVector<Vec<i8>>>>, last: LvalueRef<Const<Vec<i8>>>) {
    let values = values.const_cast();
    let last = last.const_cast();
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_26: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_27: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_30: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<Vec<i8>>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_26 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_27 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_28 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_29, {
                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                        Addition::addition(
                            (__tmp_29.as_pointer()),
                            (temporary!(__tmp_30 = Rc::new(RefCell::new((*o.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    partial_sort_copy_18(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_26.as_pointer()),
                        ParameterObject::bind(__tmp_27.as_pointer()),
                        ParameterObject::bind(__tmp_28.as_pointer()),
                        ParameterObject::bind(__tmp_29.as_pointer()),
                    )
                });
            }
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_32: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_33: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_31: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_31 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_32 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_33 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_heap_19(
                                ParameterObject::bind(__tmp_32.as_pointer()),
                                ParameterObject::bind(__tmp_33.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_31.as_pointer()))
            })
        };
        {
            temporary!(__tmp_37: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_38: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_40: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_34: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_34 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_36,
                                ({
                                    temporary!(
                                        __tmp_37 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_38 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    is_heap_until_20(
                                        __tmp_36.as_pointer(),
                                        ParameterObject::bind(__tmp_37.as_pointer()),
                                        ParameterObject::bind(__tmp_38.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_40 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_35, __tmp_39) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_35).clone()).bind_lvalue_const(),
                                        ((__tmp_39).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_34.as_pointer()))
            })
        };
        {
            temporary!(__tmp_42: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_41: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_42 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_43 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_sorted_21(
                                ParameterObject::bind(__tmp_42.as_pointer()),
                                ParameterObject::bind(__tmp_43.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_41.as_pointer()))
            })
        };
        {
            temporary!(__tmp_47: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_48: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_50: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_44: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_44 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_46,
                                ({
                                    temporary!(
                                        __tmp_47 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_48 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    is_sorted_until_22(
                                        __tmp_46.as_pointer(),
                                        ParameterObject::bind(__tmp_47.as_pointer()),
                                        ParameterObject::bind(__tmp_48.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_50 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_45, __tmp_49) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_45).clone()).bind_lvalue_const(),
                                        ((__tmp_49).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_44.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_53: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_54: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_52: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_51: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_55: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase_range(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_51,
                    Constructor::construct(
                        (__tmp_51.as_pointer()),
                        ((temporary!(__tmp_52, {
                            let __it = (temporary!(
                                __tmp_53 = Rc::new(RefCell::new((*v.borrow()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last =
                                (temporary!(__tmp_54 = Rc::new(RefCell::new((*v.borrow()).end()))))
                                    .bind_parameter_object();
                            if Cpp17EqualityComparable::is_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                Constructor::construct(
                                    (__tmp_52.as_pointer()),
                                    (__last.as_pointer().bind_rvalue(),),
                                );
                            } else {
                                object!(__write, RandomAccessIterator<Vec<i8>>, |__this| {
                                    Constructor::construct(
                                        __this,
                                        (__it.as_pointer().bind_lvalue_const(),),
                                    )
                                });
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __write.as_pointer().bind_lvalue(),
                                        );
                                        <Vec<i8> as AssignableFrom<_>>::assign_from(
                                            Indirection::indirection(
                                                __write.as_pointer().bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            ),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(
                                    __write.as_pointer().bind_lvalue(),
                                );
                                Constructor::construct(
                                    (__tmp_52.as_pointer()),
                                    (__write.as_pointer().bind_rvalue(),),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_55,
                    Constructor::construct(
                        (__tmp_55.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
            )
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_56: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_57: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_56 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_57 = Rc::new(RefCell::new((*v.borrow()).end())));
                unique_copy_23(
                    ParameterObject::bind(__tmp_56.as_pointer()),
                    ParameterObject::bind(__tmp_57.as_pointer()),
                    ({ back_inserter_0(LvalueRef::bind(o.as_pointer())) }),
                )
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_61: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_62: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_60: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_58: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_58 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_60,
                                ({
                                    temporary!(
                                        __tmp_61 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_62 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    adjacent_find_24(
                                        __tmp_60.as_pointer(),
                                        ParameterObject::bind(__tmp_61.as_pointer()),
                                        ParameterObject::bind(__tmp_62.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_64 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_59, __tmp_63) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_59).clone()).bind_lvalue_const(),
                                        ((__tmp_63).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_58.as_pointer()))
            })
        };
        {
            temporary!(__tmp_68: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_69: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_67: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_71: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_65: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_65 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_67,
                                ({
                                    temporary!(
                                        __tmp_68 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_69 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    adjacent_find_25(
                                        __tmp_67.as_pointer(),
                                        ParameterObject::bind(__tmp_68.as_pointer()),
                                        ParameterObject::bind(__tmp_69.as_pointer()),
                                        <std_less_void_>::default(),
                                    )
                                })
                            ),
                            temporary!(__tmp_71 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_66, __tmp_70) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_66).clone()).bind_lvalue_const(),
                                        ((__tmp_70).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_65.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_75: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_76: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_77: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_80: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_79: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_74: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_72: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_72 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_74,
                                ({
                                    temporary!(
                                        __tmp_75 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_76 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_77, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                        Addition::addition(
                                            (__tmp_77.as_pointer()),
                                            (temporary!(
                                                __tmp_78 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_79, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_79.as_pointer()),
                                            (temporary!(
                                                __tmp_80 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    search_26(
                                        __tmp_74.as_pointer(),
                                        ParameterObject::bind(__tmp_75.as_pointer()),
                                        ParameterObject::bind(__tmp_76.as_pointer()),
                                        ParameterObject::bind(__tmp_77.as_pointer()),
                                        ParameterObject::bind(__tmp_79.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_82 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_73, __tmp_81) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_73).clone()).bind_lvalue_const(),
                                        ((__tmp_81).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_72.as_pointer()))
            })
        };
        {
            temporary!(__tmp_86: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_91: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_90: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_93: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_83: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_83 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_85,
                                ({
                                    temporary!(
                                        __tmp_86 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_87 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_88, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                        Addition::addition(
                                            (__tmp_88.as_pointer()),
                                            (temporary!(
                                                __tmp_89 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_90, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_90.as_pointer()),
                                            (temporary!(
                                                __tmp_91 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    find_end_27(
                                        __tmp_85.as_pointer(),
                                        ParameterObject::bind(__tmp_86.as_pointer()),
                                        ParameterObject::bind(__tmp_87.as_pointer()),
                                        ParameterObject::bind(__tmp_88.as_pointer()),
                                        ParameterObject::bind(__tmp_90.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_93 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_84, __tmp_92) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_84).clone()).bind_lvalue_const(),
                                        ((__tmp_92).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_83.as_pointer()))
            })
        };
        {
            temporary!(__tmp_97: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_98: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_96: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_100: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_94 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_96,
                                ({
                                    temporary!(
                                        __tmp_97 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_98 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    search_n_28(
                                        __tmp_96.as_pointer(),
                                        ParameterObject::bind(__tmp_97.as_pointer()),
                                        ParameterObject::bind(__tmp_98.as_pointer()),
                                        2,
                                        LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                                    )
                                })
                            ),
                            temporary!(__tmp_100 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_95, __tmp_99) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_95).clone()).bind_lvalue_const(),
                                        ((__tmp_99).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_94.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_104: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_105: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_108: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_107: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_110: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_109: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_106: Value<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_103: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_112: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_101: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_101 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_103,
                                ({
                                    temporary!(
                                        __tmp_104 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_105 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_106, std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__::constructor_1(__tmp_106.as_pointer(), ParameterObject::bind(temporary!(__tmp_107, {let __n: Value<isize> = Rc::new(RefCell::new((1_isize ))); Addition::addition((__tmp_107.as_pointer()), (temporary!(__tmp_108 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , ParameterObject::bind(temporary!(__tmp_109, {let __n: Value<isize> = Rc::new(RefCell::new((3_isize ))); Addition::addition((__tmp_109.as_pointer()), (temporary!(__tmp_110 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , StringHash , <std_equal_to_void_ >::default() ) );
                                    search_29(
                                        __tmp_103.as_pointer(),
                                        ParameterObject::bind(__tmp_104.as_pointer()),
                                        ParameterObject::bind(__tmp_105.as_pointer()),
                                        LvalueRef::bind(__tmp_106.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_112 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_102, __tmp_111) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_102).clone()).bind_lvalue_const(),
                                        ((__tmp_111).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_101.as_pointer()))
            })
        };
        {
            temporary!(__tmp_116: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_117: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_120: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_119: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_122: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_121: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_118: Value<std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_115: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_124: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_113: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_113 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_115,
                                ({
                                    temporary!(
                                        __tmp_116 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_117 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_118, std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__::constructor_1(__tmp_118.as_pointer(), ParameterObject::bind(temporary!(__tmp_119, {let __n: Value<isize> = Rc::new(RefCell::new((1_isize ))); Addition::addition((__tmp_119.as_pointer()), (temporary!(__tmp_120 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , ParameterObject::bind(temporary!(__tmp_121, {let __n: Value<isize> = Rc::new(RefCell::new((3_isize ))); Addition::addition((__tmp_121.as_pointer()), (temporary!(__tmp_122 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , <std_equal_to_void_ >::default() ) );
                                    search_30(
                                        __tmp_115.as_pointer(),
                                        ParameterObject::bind(__tmp_116.as_pointer()),
                                        ParameterObject::bind(__tmp_117.as_pointer()),
                                        LvalueRef::bind(__tmp_118.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_124 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_114, __tmp_123) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_114).clone()).bind_lvalue_const(),
                                        ((__tmp_123).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_113.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_128: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_129: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_131: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_130: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_133: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_132: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_127: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_135: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_125: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_125 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_127,
                                ({
                                    temporary!(
                                        __tmp_128 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_129 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_130, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                        Addition::addition(
                                            (__tmp_130.as_pointer()),
                                            (temporary!(
                                                __tmp_131 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_132, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_132.as_pointer()),
                                            (temporary!(
                                                __tmp_133 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    find_first_of_31(
                                        __tmp_127.as_pointer(),
                                        ParameterObject::bind(__tmp_128.as_pointer()),
                                        ParameterObject::bind(__tmp_129.as_pointer()),
                                        ParameterObject::bind(__tmp_130.as_pointer()),
                                        ParameterObject::bind(__tmp_132.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_135 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_126, __tmp_134) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_126).clone()).bind_lvalue_const(),
                                        ((__tmp_134).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_125.as_pointer()))
            })
        };
        {
            temporary!(__tmp_137: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_138: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_136: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_136 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_137 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_138 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_permutation_32(
                                ParameterObject::bind(__tmp_137.as_pointer()),
                                ParameterObject::bind(__tmp_138.as_pointer()),
                                ({ vector_rbegin_33(LvalueRef::bind(v.as_pointer())) }),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_136.as_pointer()))
            })
        };
        {
            temporary!(__tmp_140: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_141: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_142: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_143: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_139: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_139 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_140 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_141 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_142 = Rc::new(RefCell::new((*o.borrow()).begin())));
                            temporary!(__tmp_143 = Rc::new(RefCell::new((*o.borrow()).end())));
                            is_permutation_34(
                                ParameterObject::bind(__tmp_140.as_pointer()),
                                ParameterObject::bind(__tmp_141.as_pointer()),
                                ParameterObject::bind(__tmp_142.as_pointer()),
                                ParameterObject::bind(__tmp_143.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_139.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_145: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_146: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_144: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P_13(LvalueRef::bind(
                    (Indirection::indirection(
                        (temporary!(__tmp_144, {
                            let __it = (temporary!(
                                __tmp_145 = Rc::new(RefCell::new((*v.borrow()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_146 = Rc::new(RefCell::new((*v.borrow()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<Vec<i8>>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_144.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }))
                        .bind_lvalue_const(),
                    ))
                    .as_pointer(),
                ))
            })
        };
        {
            temporary!(__tmp_148: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_149: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_147: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P_13(LvalueRef::bind(
                    (Indirection::indirection(
                        (temporary!(
                            __tmp_147,
                            ({
                                temporary!(
                                    __tmp_148 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                );
                                temporary!(__tmp_149 = Rc::new(RefCell::new((*v.borrow()).end())));
                                min_element_35(
                                    __tmp_147.as_pointer(),
                                    ParameterObject::bind(__tmp_148.as_pointer()),
                                    ParameterObject::bind(__tmp_149.as_pointer()),
                                )
                            })
                        ))
                        .bind_lvalue_const(),
                    ))
                    .as_pointer(),
                ))
            })
        };
        object!(
            p,
            (
                (
                    Value<RandomAccessIterator<Vec<i8>>>,
                    Value<RandomAccessIterator<Vec<i8>>>
                )
            ),
            |p| {
                temporary!(__tmp_150: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_151: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_150 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_151 = Rc::new(RefCell::new((*v.borrow()).end())));
                    minmax_element_36(
                        p.clone(),
                        ParameterObject::bind(__tmp_150.as_pointer()),
                        ParameterObject::bind(__tmp_151.as_pointer()),
                    )
                })
            }
        );
        ({
            P_13(LvalueRef::bind(
                (Indirection::indirection(({ (*p.borrow()).0.as_pointer() }).bind_lvalue_const()))
                    .as_pointer(),
            ))
        });
        ({
            P_13(LvalueRef::bind(
                (Indirection::indirection(({ (*p.borrow()).1.as_pointer() }).bind_lvalue_const()))
                    .as_pointer(),
            ))
        });
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_153: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_154: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_155: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_156: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_152: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_152 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_153 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_154 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_155 = Rc::new(RefCell::new((*o.borrow()).begin())));
                            temporary!(__tmp_156 = Rc::new(RefCell::new((*o.borrow()).end())));
                            lexicographical_compare_37(
                                ParameterObject::bind(__tmp_153.as_pointer()),
                                ParameterObject::bind(__tmp_154.as_pointer()),
                                ParameterObject::bind(__tmp_155.as_pointer()),
                                ParameterObject::bind(__tmp_156.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_152.as_pointer()))
            })
        };
        {
            temporary!(__tmp_158: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_159: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_160: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_161: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_157: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_157 = Rc::new(RefCell::new(
                        (libcc2rs::is_lt(
                            ({
                                temporary!(
                                    __tmp_158 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                );
                                temporary!(__tmp_159 = Rc::new(RefCell::new((*v.borrow()).end())));
                                temporary!(
                                    __tmp_160 = Rc::new(RefCell::new((*o.borrow()).begin()))
                                );
                                temporary!(__tmp_161 = Rc::new(RefCell::new((*o.borrow()).end())));
                                lexicographical_compare_three_way_38(
                                    ParameterObject::bind(__tmp_158.as_pointer()),
                                    ParameterObject::bind(__tmp_159.as_pointer()),
                                    ParameterObject::bind(__tmp_160.as_pointer()),
                                    ParameterObject::bind(__tmp_161.as_pointer()),
                                )
                            })
                        ))
                    ))
                );
                P_11(LvalueRef::bind(__tmp_157.as_pointer()))
            })
        };
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<Vec<i8>>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<Vec<i8>>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<Vec<i8>>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        ({
            P_13(LvalueRef::bind(
                (libcc2rs::max(
                    ({ (*v.borrow()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.borrow()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast(),
            ))
        });
        {
            temporary!(__tmp_164: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_163: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_162: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_162,
                    ({
                        temporary!(
                            __tmp_163 = Rc::new(RefCell::new(CxxInitializerList::new(
                                (temporary!(
                                    __tmp_164 = Rc::new(RefCell::new(Box::<[_]>::from([
                                        (*({ (*v.borrow()).element((0_usize)) }).upgrade().deref())
                                            .clone(),
                                        (*({ (*v.borrow()).element((1_usize)) }).upgrade().deref())
                                            .clone(),
                                        (*({ (*v.borrow()).element((2_usize)) }).upgrade().deref())
                                            .clone(),
                                    ])))
                                )
                                .decay()),
                                3
                            )))
                        );
                        min_39(
                            __tmp_162.as_pointer(),
                            ParameterObject::bind(__tmp_163.as_pointer()),
                        )
                    })
                );
                P_13(LvalueRef::bind(__tmp_162.as_pointer()))
            })
        };
        ({
            P_13(LvalueRef::bind(
                ({
                    clamp_40(
                        LvalueRef::bind(({ (*v.borrow()).element((0_usize)) })),
                        LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                        LvalueRef::bind(
                            if libcc2rs::is_lt(
                                ({
                                    StrongOrdering::from(
                                        (*({ (*v.borrow()).element((2_usize)) }).upgrade().deref())
                                            .compare_chars(
                                                (*({ (*v.borrow()).element((1_usize)) })
                                                    .upgrade()
                                                    .deref())
                                                .chars(),
                                            ),
                                    )
                                }),
                            ) {
                                ({ (*v.borrow()).element((1_usize)) })
                            } else {
                                ({ (*v.borrow()).element((2_usize)) })
                            },
                        ),
                    )
                })
                .const_cast(),
            ))
        });
        object!(
            m,
            (
                (
                    Value<LvalueRef<Const<Vec<i8>>>>,
                    Value<LvalueRef<Const<Vec<i8>>>>
                )
            ),
            |m| ({
                minmax_41(
                    m.clone(),
                    LvalueRef::bind(({ (*v.borrow()).element((0_usize)) })),
                    LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                )
            })
        );
        ({
            P_13(LvalueRef::bind({
                ((*m.borrow()).0.borrow().as_pointer()).clone()
            }))
        });
        object!(l, ((Value<Vec<i8>>, Value<Vec<i8>>)), |l| {
            temporary!(__tmp_166: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_165: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_165 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_166 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (*({ (*v.borrow()).element((0_usize)) }).upgrade().deref()).clone(),
                                (*({ (*v.borrow()).element((1_usize)) }).upgrade().deref()).clone(),
                                (*({ (*v.borrow()).element((2_usize)) }).upgrade().deref()).clone(),
                            ])))
                        )
                        .decay()),
                        3
                    )))
                );
                minmax_42(l.clone(), ParameterObject::bind(__tmp_165.as_pointer()))
            })
        });
        ({ P_13(LvalueRef::bind({ (*l.borrow()).1.as_pointer() })) });
        ({ show_15(LvalueRef::bind(v.as_pointer())) });
        ({ show_15(LvalueRef::bind(o.as_pointer())) });
        ({ show_15(LvalueRef::bind(w.as_pointer())) });
    }
}
pub fn run_43(values: LvalueRef<Const<CxxVector<i32>>>, last: LvalueRef<Const<i32>>) {
    let values = values.const_cast();
    let last = last.const_cast();
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_167: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_168: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_169: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_171: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_170: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __v: Value<RandomAccessIterator<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    temporary!(__tmp_167 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_168 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_169 = Rc::new(RefCell::new((*o.borrow()).begin())));
                    temporary!(__tmp_170, {
                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                        Addition::addition(
                            (__tmp_170.as_pointer()),
                            (temporary!(__tmp_171 = Rc::new(RefCell::new((*o.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    partial_sort_copy_44(
                        __v.as_pointer(),
                        ParameterObject::bind(__tmp_167.as_pointer()),
                        ParameterObject::bind(__tmp_168.as_pointer()),
                        ParameterObject::bind(__tmp_169.as_pointer()),
                        ParameterObject::bind(__tmp_170.as_pointer()),
                    )
                });
            }
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_173: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_174: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_172: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_172 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_173 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_174 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_heap_45(
                                ParameterObject::bind(__tmp_173.as_pointer()),
                                ParameterObject::bind(__tmp_174.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_172.as_pointer()))
            })
        };
        {
            temporary!(__tmp_178: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_179: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_177: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_181: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_175: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_175 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_177,
                                ({
                                    temporary!(
                                        __tmp_178 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_179 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    is_heap_until_46(
                                        __tmp_177.as_pointer(),
                                        ParameterObject::bind(__tmp_178.as_pointer()),
                                        ParameterObject::bind(__tmp_179.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_181 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_176, __tmp_180) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_176).clone()).bind_lvalue_const(),
                                        ((__tmp_180).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_175.as_pointer()))
            })
        };
        {
            temporary!(__tmp_183: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_184: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_182: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_182 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_183 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_184 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_sorted_47(
                                ParameterObject::bind(__tmp_183.as_pointer()),
                                ParameterObject::bind(__tmp_184.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_182.as_pointer()))
            })
        };
        {
            temporary!(__tmp_188: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_189: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_187: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_191: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_185: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_185 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_187,
                                ({
                                    temporary!(
                                        __tmp_188 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_189 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    is_sorted_until_48(
                                        __tmp_187.as_pointer(),
                                        ParameterObject::bind(__tmp_188.as_pointer()),
                                        ParameterObject::bind(__tmp_189.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_191 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_186, __tmp_190) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_186).clone()).bind_lvalue_const(),
                                        ((__tmp_190).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_185.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_194: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_195: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_193: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_192: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_196: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            CxxVector::erase_range(
                (v.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_192,
                    Constructor::construct(
                        (__tmp_192.as_pointer()),
                        ((temporary!(__tmp_193, {
                            let __it = (temporary!(
                                __tmp_194 = Rc::new(RefCell::new((*v.borrow()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_195 = Rc::new(RefCell::new((*v.borrow()).end()))
                            ))
                            .bind_parameter_object();
                            if Cpp17EqualityComparable::is_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                Constructor::construct(
                                    (__tmp_193.as_pointer()),
                                    (__last.as_pointer().bind_rvalue(),),
                                );
                            } else {
                                object!(__write, RandomAccessIterator<i32>, |__this| {
                                    Constructor::construct(
                                        __this,
                                        (__it.as_pointer().bind_lvalue_const(),),
                                    )
                                });
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        PrefixIncrement::prefix_increment(
                                            __write.as_pointer().bind_lvalue(),
                                        );
                                        <i32 as AssignableFrom<_>>::assign_from(
                                            Indirection::indirection(
                                                __write.as_pointer().bind_lvalue_const(),
                                            ),
                                            Indirection::indirection(
                                                __it.as_pointer().bind_lvalue_const(),
                                            ),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(
                                    __write.as_pointer().bind_lvalue(),
                                );
                                Constructor::construct(
                                    (__tmp_193.as_pointer()),
                                    (__write.as_pointer().bind_rvalue(),),
                                );
                            }
                        }))
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_196,
                    Constructor::construct(
                        (__tmp_196.as_pointer()),
                        (
                            (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                                .bind_lvalue_const(),
                        )
                    )
                ))
                .bind_parameter_object(),
            )
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_197: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_198: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_197 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_198 = Rc::new(RefCell::new((*v.borrow()).end())));
                unique_copy_49(
                    ParameterObject::bind(__tmp_197.as_pointer()),
                    ParameterObject::bind(__tmp_198.as_pointer()),
                    ({ back_inserter_1(LvalueRef::bind(o.as_pointer())) }),
                )
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_202: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_203: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_201: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_205: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_199: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_199 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_201,
                                ({
                                    temporary!(
                                        __tmp_202 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_203 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    adjacent_find_50(
                                        __tmp_201.as_pointer(),
                                        ParameterObject::bind(__tmp_202.as_pointer()),
                                        ParameterObject::bind(__tmp_203.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_205 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_200, __tmp_204) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_200).clone()).bind_lvalue_const(),
                                        ((__tmp_204).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_199.as_pointer()))
            })
        };
        {
            temporary!(__tmp_209: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_210: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_208: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_212: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_206: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_206 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_208,
                                ({
                                    temporary!(
                                        __tmp_209 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_210 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    adjacent_find_51(
                                        __tmp_208.as_pointer(),
                                        ParameterObject::bind(__tmp_209.as_pointer()),
                                        ParameterObject::bind(__tmp_210.as_pointer()),
                                        <std_less_void_>::default(),
                                    )
                                })
                            ),
                            temporary!(__tmp_212 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_207, __tmp_211) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_207).clone()).bind_lvalue_const(),
                                        ((__tmp_211).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_206.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_216: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_217: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_219: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_218: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_221: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_220: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_215: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_223: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_213: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_213 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_215,
                                ({
                                    temporary!(
                                        __tmp_216 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_217 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_218, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                        Addition::addition(
                                            (__tmp_218.as_pointer()),
                                            (temporary!(
                                                __tmp_219 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_220, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_220.as_pointer()),
                                            (temporary!(
                                                __tmp_221 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    search_52(
                                        __tmp_215.as_pointer(),
                                        ParameterObject::bind(__tmp_216.as_pointer()),
                                        ParameterObject::bind(__tmp_217.as_pointer()),
                                        ParameterObject::bind(__tmp_218.as_pointer()),
                                        ParameterObject::bind(__tmp_220.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_223 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_214, __tmp_222) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_214).clone()).bind_lvalue_const(),
                                        ((__tmp_222).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_213.as_pointer()))
            })
        };
        {
            temporary!(__tmp_227: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_228: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_230: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_229: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_232: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_231: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_226: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_234: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_224: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_224 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_226,
                                ({
                                    temporary!(
                                        __tmp_227 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_228 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_229, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                                        Addition::addition(
                                            (__tmp_229.as_pointer()),
                                            (temporary!(
                                                __tmp_230 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_231, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_231.as_pointer()),
                                            (temporary!(
                                                __tmp_232 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    find_end_53(
                                        __tmp_226.as_pointer(),
                                        ParameterObject::bind(__tmp_227.as_pointer()),
                                        ParameterObject::bind(__tmp_228.as_pointer()),
                                        ParameterObject::bind(__tmp_229.as_pointer()),
                                        ParameterObject::bind(__tmp_231.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_234 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_225, __tmp_233) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_225).clone()).bind_lvalue_const(),
                                        ((__tmp_233).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_224.as_pointer()))
            })
        };
        {
            temporary!(__tmp_238: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_239: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_237: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_241: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_235: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_235 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_237,
                                ({
                                    temporary!(
                                        __tmp_238 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_239 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    search_n_54(
                                        __tmp_237.as_pointer(),
                                        ParameterObject::bind(__tmp_238.as_pointer()),
                                        ParameterObject::bind(__tmp_239.as_pointer()),
                                        2,
                                        LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                                    )
                                })
                            ),
                            temporary!(__tmp_241 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_236, __tmp_240) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_236).clone()).bind_lvalue_const(),
                                        ((__tmp_240).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_235.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_245: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_246: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_249: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_248: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_251: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_250: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_247: Value<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_244: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_253: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_242: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_242 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_244,
                                ({
                                    temporary!(
                                        __tmp_245 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_246 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_247, std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__::constructor_1(__tmp_247.as_pointer(), ParameterObject::bind(temporary!(__tmp_248, {let __n: Value<isize> = Rc::new(RefCell::new((1_isize ))); Addition::addition((__tmp_248.as_pointer()), (temporary!(__tmp_249 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , ParameterObject::bind(temporary!(__tmp_250, {let __n: Value<isize> = Rc::new(RefCell::new((3_isize ))); Addition::addition((__tmp_250.as_pointer()), (temporary!(__tmp_251 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , <std_hash_int_ >::default() , <std_equal_to_void_ >::default() ) );
                                    search_55(
                                        __tmp_244.as_pointer(),
                                        ParameterObject::bind(__tmp_245.as_pointer()),
                                        ParameterObject::bind(__tmp_246.as_pointer()),
                                        LvalueRef::bind(__tmp_247.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_253 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_243, __tmp_252) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_243).clone()).bind_lvalue_const(),
                                        ((__tmp_252).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_242.as_pointer()))
            })
        };
        {
            temporary!(__tmp_257: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_258: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_261: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_260: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_263: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_262: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_259: Value<std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_256: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_265: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_254: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_254 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_256,
                                ({
                                    temporary!(
                                        __tmp_257 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_258 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_259, std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__::constructor_1(__tmp_259.as_pointer(), ParameterObject::bind(temporary!(__tmp_260, {let __n: Value<isize> = Rc::new(RefCell::new((1_isize ))); Addition::addition((__tmp_260.as_pointer()), (temporary!(__tmp_261 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , ParameterObject::bind(temporary!(__tmp_262, {let __n: Value<isize> = Rc::new(RefCell::new((3_isize ))); Addition::addition((__tmp_262.as_pointer()), (temporary!(__tmp_263 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) , <std_equal_to_void_ >::default() ) );
                                    search_56(
                                        __tmp_256.as_pointer(),
                                        ParameterObject::bind(__tmp_257.as_pointer()),
                                        ParameterObject::bind(__tmp_258.as_pointer()),
                                        LvalueRef::bind(__tmp_259.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_265 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_255, __tmp_264) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_255).clone()).bind_lvalue_const(),
                                        ((__tmp_264).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_254.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_269: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_270: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_272: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_271: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_274: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_273: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_268: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_276: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_266: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_266 = Rc::new(RefCell::new(
                        ((match (
                            temporary!(
                                __tmp_268,
                                ({
                                    temporary!(
                                        __tmp_269 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_270 = Rc::new(RefCell::new((*v.borrow()).end()))
                                    );
                                    temporary!(__tmp_271, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                                        Addition::addition(
                                            (__tmp_271.as_pointer()),
                                            (temporary!(
                                                __tmp_272 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    temporary!(__tmp_273, {
                                        let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                                        Addition::addition(
                                            (__tmp_273.as_pointer()),
                                            (temporary!(
                                                __tmp_274 =
                                                    Rc::new(RefCell::new((*v.borrow()).begin()))
                                            ))
                                            .bind_lvalue_const(),
                                            __n.as_pointer().bind_lvalue_const(),
                                        )
                                    });
                                    find_first_of_57(
                                        __tmp_268.as_pointer(),
                                        ParameterObject::bind(__tmp_269.as_pointer()),
                                        ParameterObject::bind(__tmp_270.as_pointer()),
                                        ParameterObject::bind(__tmp_271.as_pointer()),
                                        ParameterObject::bind(__tmp_273.as_pointer()),
                                    )
                                })
                            ),
                            temporary!(__tmp_276 = Rc::new(RefCell::new((*v.borrow()).begin()))),
                        ) {
                            (__tmp_267, __tmp_275) => {
                                {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_267).clone()).bind_lvalue_const(),
                                        ((__tmp_275).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }
                        }) as i64)
                    ))
                );
                P_12(LvalueRef::bind(__tmp_266.as_pointer()))
            })
        };
        {
            temporary!(__tmp_278: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_279: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_277: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_277 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_278 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_279 = Rc::new(RefCell::new((*v.borrow()).end())));
                            is_permutation_58(
                                ParameterObject::bind(__tmp_278.as_pointer()),
                                ParameterObject::bind(__tmp_279.as_pointer()),
                                ({ vector_rbegin_59(LvalueRef::bind(v.as_pointer())) }),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_277.as_pointer()))
            })
        };
        {
            temporary!(__tmp_281: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_282: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_283: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_284: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_280: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_280 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_281 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_282 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_283 = Rc::new(RefCell::new((*o.borrow()).begin())));
                            temporary!(__tmp_284 = Rc::new(RefCell::new((*o.borrow()).end())));
                            is_permutation_60(
                                ParameterObject::bind(__tmp_281.as_pointer()),
                                ParameterObject::bind(__tmp_282.as_pointer()),
                                ParameterObject::bind(__tmp_283.as_pointer()),
                                ParameterObject::bind(__tmp_284.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_280.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_286: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_287: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_285: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P_14(LvalueRef::bind(
                    (Indirection::indirection(
                        (temporary!(__tmp_285, {
                            let __it = (temporary!(
                                __tmp_286 = Rc::new(RefCell::new((*v.borrow()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_287 = Rc::new(RefCell::new((*v.borrow()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<i32>, |__this| {
                                Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),),
                                )
                            });
                            if NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) {
                                    if LessThanComparable::is_less(
                                        Indirection::indirection(
                                            __best.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    ) {
                                        CopyAssignable::copy_assign(
                                            __best.as_pointer().bind_lvalue(),
                                            __it.as_pointer().bind_lvalue_const(),
                                        );
                                    }
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                            }
                            Constructor::construct(
                                (__tmp_285.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }))
                        .bind_lvalue_const(),
                    ))
                    .as_pointer(),
                ))
            })
        };
        {
            temporary!(__tmp_289: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_290: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_288: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                P_14(LvalueRef::bind(
                    (Indirection::indirection(
                        (temporary!(
                            __tmp_288,
                            ({
                                temporary!(
                                    __tmp_289 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                );
                                temporary!(__tmp_290 = Rc::new(RefCell::new((*v.borrow()).end())));
                                min_element_61(
                                    __tmp_288.as_pointer(),
                                    ParameterObject::bind(__tmp_289.as_pointer()),
                                    ParameterObject::bind(__tmp_290.as_pointer()),
                                )
                            })
                        ))
                        .bind_lvalue_const(),
                    ))
                    .as_pointer(),
                ))
            })
        };
        object!(
            p,
            (
                (
                    Value<RandomAccessIterator<i32>>,
                    Value<RandomAccessIterator<i32>>
                )
            ),
            |p| {
                temporary!(__tmp_291: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_292: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(__tmp_291 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_292 = Rc::new(RefCell::new((*v.borrow()).end())));
                    minmax_element_62(
                        p.clone(),
                        ParameterObject::bind(__tmp_291.as_pointer()),
                        ParameterObject::bind(__tmp_292.as_pointer()),
                    )
                })
            }
        );
        ({
            P_14(LvalueRef::bind(
                (Indirection::indirection(({ (*p.borrow()).0.as_pointer() }).bind_lvalue_const()))
                    .as_pointer(),
            ))
        });
        ({
            P_14(LvalueRef::bind(
                (Indirection::indirection(({ (*p.borrow()).1.as_pointer() }).bind_lvalue_const()))
                    .as_pointer(),
            ))
        });
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        {
            temporary!(__tmp_294: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_295: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_296: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_297: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_293: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_293 = Rc::new(RefCell::new(
                        ({
                            temporary!(__tmp_294 = Rc::new(RefCell::new((*v.borrow()).begin())));
                            temporary!(__tmp_295 = Rc::new(RefCell::new((*v.borrow()).end())));
                            temporary!(__tmp_296 = Rc::new(RefCell::new((*o.borrow()).begin())));
                            temporary!(__tmp_297 = Rc::new(RefCell::new((*o.borrow()).end())));
                            lexicographical_compare_63(
                                ParameterObject::bind(__tmp_294.as_pointer()),
                                ParameterObject::bind(__tmp_295.as_pointer()),
                                ParameterObject::bind(__tmp_296.as_pointer()),
                                ParameterObject::bind(__tmp_297.as_pointer()),
                            )
                        })
                    ))
                );
                P_11(LvalueRef::bind(__tmp_293.as_pointer()))
            })
        };
        {
            temporary!(__tmp_299: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_300: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_301: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_302: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_298: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_298 = Rc::new(RefCell::new(
                        (libcc2rs::is_lt(
                            ({
                                temporary!(
                                    __tmp_299 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                );
                                temporary!(__tmp_300 = Rc::new(RefCell::new((*v.borrow()).end())));
                                temporary!(
                                    __tmp_301 = Rc::new(RefCell::new((*o.borrow()).begin()))
                                );
                                temporary!(__tmp_302 = Rc::new(RefCell::new((*o.borrow()).end())));
                                lexicographical_compare_three_way_64(
                                    ParameterObject::bind(__tmp_299.as_pointer()),
                                    ParameterObject::bind(__tmp_300.as_pointer()),
                                    ParameterObject::bind(__tmp_301.as_pointer()),
                                    ParameterObject::bind(__tmp_302.as_pointer()),
                                )
                            })
                        ))
                    ))
                );
                P_11(LvalueRef::bind(__tmp_298.as_pointer()))
            })
        };
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
    {
        object!(v, (CxxVector<i32>), |v| CxxVector::construct(
            (v.clone()),
            (((values).clone()).bind_lvalue_const(),)
        ));
        object!(o, (CxxVector<i32>), |o| CxxVector::construct(
            (o.clone()),
            (({ (*v.borrow()).size() }),)
        ));
        object!(w, (CxxVector<i32>), |w| CxxVector::construct(
            (w.clone()),
            ()
        ));
        ({
            P_14(LvalueRef::bind(
                (libcc2rs::max(
                    ({ (*v.borrow()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.borrow()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast(),
            ))
        });
        {
            temporary!(__tmp_305: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_304: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_303: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_303 = Rc::new(RefCell::new(
                        ({
                            temporary!(
                                __tmp_304 = Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_305 = Rc::new(RefCell::new(Box::<[_]>::from([
                                            (({ (*v.borrow()).element((0_usize)) }).read()),
                                            (({ (*v.borrow()).element((1_usize)) }).read()),
                                            (({ (*v.borrow()).element((2_usize)) }).read()),
                                        ])))
                                    )
                                    .decay()),
                                    3
                                )))
                            );
                            min_65(ParameterObject::bind(__tmp_304.as_pointer()))
                        })
                    ))
                );
                P_14(LvalueRef::bind(__tmp_303.as_pointer()))
            })
        };
        ({
            P_14(LvalueRef::bind(
                ({
                    clamp_66(
                        LvalueRef::bind(({ (*v.borrow()).element((0_usize)) })),
                        LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                        LvalueRef::bind(
                            if ((({ (*v.borrow()).element((2_usize)) }).read())
                                < (({ (*v.borrow()).element((1_usize)) }).read()))
                            {
                                ({ (*v.borrow()).element((1_usize)) })
                            } else {
                                ({ (*v.borrow()).element((2_usize)) })
                            },
                        ),
                    )
                })
                .const_cast(),
            ))
        });
        object!(
            m,
            ((Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i32>>>)),
            |m| ({
                minmax_67(
                    m.clone(),
                    LvalueRef::bind(({ (*v.borrow()).element((0_usize)) })),
                    LvalueRef::bind(({ (*v.borrow()).element((1_usize)) })),
                )
            })
        );
        ({
            P_14(LvalueRef::bind({
                ((*m.borrow()).0.borrow().as_pointer()).clone()
            }))
        });
        object!(l, ((Value<i32>, Value<i32>)), |l| {
            temporary!(__tmp_307: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_306: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_306 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_307 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (({ (*v.borrow()).element((0_usize)) }).read()),
                                (({ (*v.borrow()).element((1_usize)) }).read()),
                                (({ (*v.borrow()).element((2_usize)) }).read()),
                            ])))
                        )
                        .decay()),
                        3
                    )))
                );
                minmax_68(l.clone(), ParameterObject::bind(__tmp_306.as_pointer()))
            })
        });
        ({ P_14(LvalueRef::bind({ (*l.borrow()).1.as_pointer() })) });
        ({ show_16(LvalueRef::bind(v.as_pointer())) });
        ({ show_16(LvalueRef::bind(o.as_pointer())) });
        ({ show_16(LvalueRef::bind(w.as_pointer())) });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_309: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_308: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_310: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_308,
                CxxVector::construct(
                    (__tmp_308.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_309 = Rc::new(RefCell::new(Box::<[_]>::from([
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"d")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"e")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay()),
                        6
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            temporary!(
                __tmp_310 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            run_17(
                LvalueRef::bind(__tmp_308.as_pointer()),
                LvalueRef::bind(__tmp_310.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_311: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_312: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_311,
                CxxVector::construct(
                    (__tmp_311.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 2, 1, 5, 3,])))).decay()),
                        6
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            temporary!(__tmp_312 = Rc::new(RefCell::new(9)));
            run_43(
                LvalueRef::bind(__tmp_311.as_pointer()),
                LvalueRef::bind(__tmp_312.as_pointer()),
            )
        })
    };
    0
}
pub fn find_first_of_31(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
                    Constructor::construct((it.clone()), (((first2).clone()).bind_lvalue_const(),))
                });
                'loop_: while NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((last2).clone()).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if (&(*(Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref()))
                            == (&(*(Indirection::indirection(
                                (it.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref()))
                        {
                            Constructor::construct(
                                (__return.clone()),
                                (((first1).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
                }
            }
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last1).clone()).bind_rvalue(),));
    return;
}
pub fn find_first_of_57(
    __return: Ptr<RandomAccessIterator<i32>>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(
                    it,
                    (RandomAccessIterator<i32>),
                    |it| Constructor::construct(
                        (it.clone()),
                        (((first2).clone()).bind_lvalue_const(),)
                    )
                );
                'loop_: while NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((last2).clone()).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .read())
                            == ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                                .read()))
                        {
                            Constructor::construct(
                                (__return.clone()),
                                (((first1).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
                }
            }
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last1).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_find_24(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<i8>>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if (&(*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref()))
            == (&(*(Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .upgrade()
                .deref()))
        {
            Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_find_50(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            == ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read()))
        {
            Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_find_25(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    pred: std_less_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<std_less_void_> = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<i8>>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if ({
            std_less_void_ :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(pred .as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((next .as_pointer() ).bind_lvalue_const())).as_pointer() ) , )
        }) {
            Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn adjacent_find_51(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: std_less_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<std_less_void_> = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if ({
            std_less_void_::operator_call_1_int_ref_int_ref(
                LvalueRef::bind(pred.as_pointer()),
                LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ),
            )
        }) {
            Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
            return;
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_permutation_32(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let last2 : Value<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = Rc::new(RefCell::new((first2 ).clone() )) ;
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_inc_8 ( LvalueRef::bind(last2 .as_pointer() ) , ) ;
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, (RandomAccessIterator<Vec<i8>>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first1).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last1).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*(Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref()))
                                == (&(*(Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref()))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                {
                    let other : Value<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = Rc::new(RefCell::new((first2 ).clone() )) ;
                    'loop_: while !({
                        operator_eq_2(
                            LvalueRef::bind(other.as_pointer()),
                            LvalueRef::bind(last2.as_pointer()),
                        )
                    }) {
                        'for_body: {
                            if (&(*(( { std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_deref ( LvalueRef::bind(other .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ) == (&(*(Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).as_pointer() .upgrade().deref()) ) { difference . prefix_dec () ;
}
                        }
                        std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_inc_8 ( LvalueRef::bind(other .as_pointer() ) , ) ;
                    }
                }
                if (difference != 0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return true;
}
pub fn is_permutation_58(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    mut first2 : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let last2 : Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new((first2 ).clone() )) ;
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(last2 .as_pointer() ) , ) ;
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                let mut difference: i64 = 0_i64;
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first1).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last1).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (((Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read())
                                == ((Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .read()))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                {
                    let other : Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new((first2 ).clone() )) ;
                    'loop_: while !({
                        operator_eq_3(
                            LvalueRef::bind(other.as_pointer()),
                            LvalueRef::bind(last2.as_pointer()),
                        )
                    }) {
                        'for_body: {
                            if ( ((( { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(other .as_pointer() ) , ) } ) ).as_pointer().read()) == ((Indirection::indirection((it .as_pointer() ).bind_lvalue_const())).as_pointer() .read()) ) { difference . prefix_dec () ;
}
                        }
                        std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_8 ( LvalueRef::bind(other .as_pointer() ) , ) ;
                    }
                }
                if (difference != 0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return true;
}
pub fn is_permutation_34(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let mut difference: i64 = 0_i64;
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_inc();
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first2).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_dec();
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    if (difference != 0_i64) {
        return false;
    }
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, (RandomAccessIterator<Vec<i8>>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first1).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last1).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*(Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref()))
                                == (&(*(Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref()))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                {
                    object!(other, (RandomAccessIterator<Vec<i8>>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first2).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last2).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (&(*(Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref()))
                                == (&(*(Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref()))
                            {
                                difference.prefix_dec();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                if (difference != 0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return true;
}
pub fn is_permutation_60(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let mut difference: i64 = 0_i64;
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_inc();
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first2).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                difference.prefix_dec();
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    if (difference != 0_i64) {
        return false;
    }
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first1).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first1).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last1).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (((Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read())
                                == ((Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .read()))
                            {
                                difference.prefix_inc();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                {
                    object!(other, (RandomAccessIterator<i32>), |other| {
                        Constructor::construct(
                            (other.clone()),
                            (((first2).clone()).bind_lvalue_const(),),
                        )
                    });
                    'loop_: while NotEqualComparable::is_not_equal(
                        (other.as_pointer()).bind_lvalue_const(),
                        ((last2).clone()).bind_lvalue_const(),
                    ) {
                        'for_body: {
                            if (((Indirection::indirection(
                                (other.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read())
                                == ((Indirection::indirection(
                                    (it.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .read()))
                            {
                                difference.prefix_dec();
                            }
                        }
                        PrefixIncrement::prefix_increment((other.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                }
                if (difference != 0_i64) {
                    return false;
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    return true;
}
pub fn search_26(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let s_first = s_first.as_pointer();
    let s_last = s_last.as_pointer();
    'loop_: while true {
        'for_body: {
            object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
                Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
            });
            {
                object!(s_it, (RandomAccessIterator<Vec<i8>>), |s_it| {
                    Constructor::construct(
                        (s_it.clone()),
                        (((s_first).clone()).bind_lvalue_const(),),
                    )
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (s_it.as_pointer()).bind_lvalue_const(),
                            ((s_last).clone()).bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__return.clone()),
                                (((first).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (it.as_pointer()).bind_lvalue_const(),
                            ((last).clone()).bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__return.clone()),
                                (((last).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                        if !((&(*(Indirection::indirection(
                            (it.as_pointer()).bind_lvalue_const(),
                        ))
                        .as_pointer()
                        .upgrade()
                        .deref()))
                            == (&(*(Indirection::indirection(
                                (s_it.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref())))
                        {
                            break 'loop_;
                        }
                        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                    PrefixIncrement::prefix_increment((s_it.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn search_52(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let s_first = s_first.as_pointer();
    let s_last = s_last.as_pointer();
    'loop_: while true {
        'for_body: {
            object!(
                it,
                (RandomAccessIterator<i32>),
                |it| Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
            );
            {
                object!(s_it, (RandomAccessIterator<i32>), |s_it| {
                    Constructor::construct(
                        (s_it.clone()),
                        (((s_first).clone()).bind_lvalue_const(),),
                    )
                });
                'loop_: while true {
                    'for_body: {
                        if Cpp17EqualityComparable::is_equal(
                            (s_it.as_pointer()).bind_lvalue_const(),
                            ((s_last).clone()).bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__return.clone()),
                                (((first).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                        if Cpp17EqualityComparable::is_equal(
                            (it.as_pointer()).bind_lvalue_const(),
                            ((last).clone()).bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__return.clone()),
                                (((last).clone()).bind_rvalue(),),
                            );
                            return;
                        }
                        if !(((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .read())
                            == ((Indirection::indirection(
                                (s_it.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .read()))
                        {
                            break 'loop_;
                        }
                        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer();
                    }
                    PrefixIncrement::prefix_increment((s_it.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn search_n_28(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut n: i32,
    value: LvalueRef<Const<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    if (n <= 0) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if !((&(*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref()))
            == (&(*value.upgrade().deref())))
        {
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            continue 'loop_;
        }
        object!(start, (RandomAccessIterator<Vec<i8>>), |start| {
            Constructor::construct((start.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        let mut found: i32 = 0;
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )) && ((&(*(Indirection::indirection(
            ((first).clone()).bind_lvalue_const(),
        ))
        .as_pointer()
        .upgrade()
        .deref()))
            == (&(*value.upgrade().deref())))
        {
            found.prefix_inc();
            if (found == n) {
                Constructor::construct((__return.clone()), ((start.as_pointer()).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn search_n_54(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    if (n <= 0) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        if !({
            ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
        } == { (value.read()) })
        {
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            continue 'loop_;
        }
        object!(start, (RandomAccessIterator<i32>), |start| {
            Constructor::construct((start.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        let mut found: i32 = 0;
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )) && ({
            ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
        } == { (value.read()) })
        {
            found.prefix_inc();
            if (found == n) {
                Constructor::construct((__return.clone()), ((start.as_pointer()).bind_rvalue(),));
                return;
            }
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn find_end_27(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    s_first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    s_last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let s_first = s_first.as_pointer();
    let s_last = s_last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((s_first).clone()).bind_lvalue_const(),
        ((s_last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<Vec<i8>>), |result| {
        Constructor::construct((result.clone()), (((last).clone()).bind_lvalue_const(),))
    });
    'loop_: while true {
        object!(found, (RandomAccessIterator<Vec<i8>>), |found| {
            temporary!(__tmp_313: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_314: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_315: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_316: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_313,
                    Constructor::construct(
                        (__tmp_313.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_314,
                    Constructor::construct(
                        (__tmp_314.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_315,
                    Constructor::construct(
                        (__tmp_315.as_pointer()),
                        (((s_first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_316,
                    Constructor::construct(
                        (__tmp_316.as_pointer()),
                        (((s_last).clone()).bind_lvalue_const(),)
                    )
                );
                search_26(
                    found.clone(),
                    ParameterObject::bind(__tmp_313.as_pointer()),
                    ParameterObject::bind(__tmp_314.as_pointer()),
                    ParameterObject::bind(__tmp_315.as_pointer()),
                    ParameterObject::bind(__tmp_316.as_pointer()),
                )
            })
        });
        if Cpp17EqualityComparable::is_equal(
            (found.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
            return;
        }
        CopyAssignable::copy_assign(
            (result.as_pointer()).bind_lvalue(),
            (found.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            ((first).clone()).bind_lvalue(),
            (found.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn find_end_53(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    s_first: ParameterObject<RandomAccessIterator<i32>>,
    s_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let s_first = s_first.as_pointer();
    let s_last = s_last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((s_first).clone()).bind_lvalue_const(),
        ((s_last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<i32>), |result| {
        Constructor::construct((result.clone()), (((last).clone()).bind_lvalue_const(),))
    });
    'loop_: while true {
        object!(found, (RandomAccessIterator<i32>), |found| {
            temporary!(__tmp_317: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_318: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_319: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_320: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_317,
                    Constructor::construct(
                        (__tmp_317.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_318,
                    Constructor::construct(
                        (__tmp_318.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_319,
                    Constructor::construct(
                        (__tmp_319.as_pointer()),
                        (((s_first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_320,
                    Constructor::construct(
                        (__tmp_320.as_pointer()),
                        (((s_last).clone()).bind_lvalue_const(),)
                    )
                );
                search_52(
                    found.clone(),
                    ParameterObject::bind(__tmp_317.as_pointer()),
                    ParameterObject::bind(__tmp_318.as_pointer()),
                    ParameterObject::bind(__tmp_319.as_pointer()),
                    ParameterObject::bind(__tmp_320.as_pointer()),
                )
            })
        });
        if Cpp17EqualityComparable::is_equal(
            (found.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
            return;
        }
        CopyAssignable::copy_assign(
            (result.as_pointer()).bind_lvalue(),
            (found.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        CopyAssignable::copy_assign(
            ((first).clone()).bind_lvalue(),
            (found.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn search_29(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let searcher = searcher.const_cast();
    {
        temporary!(__tmp_322: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_323: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_321: Value<(Value<RandomAccessIterator<Vec<i8>>>, Value<RandomAccessIterator<Vec<i8>>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct((__return.clone()), ((((*temporary!(__tmp_321, ( { temporary!(__tmp_322, Constructor::construct((__tmp_322.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_323, Constructor::construct((__tmp_323.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind((searcher ).clone()) , __tmp_321.as_pointer() , ParameterObject::bind(__tmp_322.as_pointer()) , ParameterObject::bind(__tmp_323.as_pointer()) , ) } ) ) .upgrade().deref()) ).0 .as_pointer() ).bind_rvalue(),))
    };
    return;
}
pub fn search_30(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let searcher = searcher.const_cast();
    {
        temporary!(__tmp_325: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_326: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_324: Value<(Value<RandomAccessIterator<Vec<i8>>>, Value<RandomAccessIterator<Vec<i8>>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct((__return.clone()), ((((*temporary!(__tmp_324, ( { temporary!(__tmp_325, Constructor::construct((__tmp_325.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_326, Constructor::construct((__tmp_326.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind((searcher ).clone()) , __tmp_324.as_pointer() , ParameterObject::bind(__tmp_325.as_pointer()) , ParameterObject::bind(__tmp_326.as_pointer()) , ) } ) ) .upgrade().deref()) ).0 .as_pointer() ).bind_rvalue(),))
    };
    return;
}
pub fn search_55(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let searcher = searcher.const_cast();
    {
        temporary!(__tmp_328: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_329: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_327: Value<(Value<RandomAccessIterator<i32>>, Value<RandomAccessIterator<i32>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct((__return.clone()), ((((*temporary!(__tmp_327, ( { temporary!(__tmp_328, Constructor::construct((__tmp_328.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_329, Constructor::construct((__tmp_329.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_boyer_moore_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_hash_int___std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind((searcher ).clone()) , __tmp_327.as_pointer() , ParameterObject::bind(__tmp_328.as_pointer()) , ParameterObject::bind(__tmp_329.as_pointer()) , ) } ) ) .upgrade().deref()) ).0 .as_pointer() ).bind_rvalue(),))
    };
    return;
}
pub fn search_56(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    searcher: LvalueRef<Const<std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let searcher = searcher.const_cast();
    {
        temporary!(__tmp_331: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_332: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_330: Value<(Value<RandomAccessIterator<i32>>, Value<RandomAccessIterator<i32>>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Constructor::construct((__return.clone()), ((((*temporary!(__tmp_330, ( { temporary!(__tmp_331, Constructor::construct((__tmp_331.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_332, Constructor::construct((__tmp_332.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_default_searcher___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_equal_to_void__ :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind((searcher ).clone()) , __tmp_330.as_pointer() , ParameterObject::bind(__tmp_331.as_pointer()) , ParameterObject::bind(__tmp_332.as_pointer()) , ) } ) ) .upgrade().deref()) ).0 .as_pointer() ).bind_rvalue(),))
    };
    return;
}pub fn unique_copy_23 ( first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , out : std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____{
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out : Value<std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >  = Rc::new(RefCell::new(out)) ;
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return (*out.borrow()).clone();
    }
    let value: Value<Vec<i8>> = Rc::new(RefCell::new(
        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_value = DestroyGuard::new(&value);
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( value .as_pointer() ) , ) ;
    std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((&(*value.borrow()))
                == (&(*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .upgrade()
                    .deref())))
            {
                {
                    (*value.borrow_mut()) = ({
                        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .clone()
                    });
                };
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( value .as_pointer() ) , ) ;
                std_back_insert_iterator_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn unique_copy_49(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return (*out.borrow()).clone();
    }
    let value: Value<i32> = Rc::new(RefCell::new(
        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
            .as_pointer()
            .read()),
    ));
    std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_assign_2(
        LvalueRef::bind(
            ({
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_deref(
                    LvalueRef::bind(out.as_pointer()),
                )
            })
            .as_pointer(),
        ),
        LvalueRef::bind(value.as_pointer()),
    );
    std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(LvalueRef::bind(
        out.as_pointer(),
    ));
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((*value.borrow())
                == ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                (*value.borrow_mut()) =
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read());
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( value .as_pointer() ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(out.as_pointer()),
                );
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn is_sorted_until_22(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<Vec<i8>>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*(Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .compare_chars(
                            (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .chars(),
                        ),
                    )
                }),
            ) {
                Constructor::construct((__return.clone()), ((next.as_pointer()).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_until_48(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                Constructor::construct((__return.clone()), ((next.as_pointer()).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_21(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_334: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_335: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_333: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_333,
                ({
                    temporary!(
                        __tmp_334,
                        Constructor::construct(
                            (__tmp_334.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_335,
                        Constructor::construct(
                            (__tmp_335.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    is_sorted_until_22(
                        __tmp_333.as_pointer(),
                        ParameterObject::bind(__tmp_334.as_pointer()),
                        ParameterObject::bind(__tmp_335.as_pointer()),
                    )
                })
            ))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn is_sorted_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_337: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_338: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_336: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_336,
                ({
                    temporary!(
                        __tmp_337,
                        Constructor::construct(
                            (__tmp_337.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_338,
                        Constructor::construct(
                            (__tmp_338.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    is_sorted_until_48(
                        __tmp_336.as_pointer(),
                        ParameterObject::bind(__tmp_337.as_pointer()),
                        ParameterObject::bind(__tmp_338.as_pointer()),
                    )
                })
            ))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn sift_down_69(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = first.as_pointer();
    'loop_: while true {
        let mut child: i64 = ((2_i64 * parent) + 1_i64);
        if (child >= n) {
            return;
        }
        if ((child + 1_i64) < n)
            && (libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*{
                            let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                            Subscripting::subscripting(
                                ((first).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                            .as_pointer()
                        }
                        .upgrade()
                        .deref())
                        .compare_chars(
                            (*{
                                let __n: Value<isize> =
                                    Rc::new(RefCell::new(((child + 1_i64) as isize)));
                                Subscripting::subscripting(
                                    ((first).clone()).bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                                .as_pointer()
                            }
                            .upgrade()
                            .deref())
                            .chars(),
                        ),
                    )
                }),
            ))
        {
            child.prefix_inc();
        }
        if !(libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*{
                        let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }
                    .upgrade()
                    .deref())
                    .compare_chars(
                        (*{
                            let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                            Subscripting::subscripting(
                                ((first).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                            .as_pointer()
                        }
                        .upgrade()
                        .deref())
                        .chars(),
                    ),
                )
            }),
        )) {
            return;
        }
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub fn sift_down_70(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = first.as_pointer();
    'loop_: while true {
        let mut child: i64 = ((2_i64 * parent) + 1_i64);
        if (child >= n) {
            return;
        }
        if ((child + 1_i64) < n)
            && (({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
                < ({
                    let __n: Value<isize> = Rc::new(RefCell::new(((child + 1_i64) as isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .read()))
        {
            child.prefix_inc();
        }
        if !(({
            let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .read())
            < ({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read()))
        {
            return;
        }
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub fn pop_heap_71(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    if (n > 0_isize) {
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((0_isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((n)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_339: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_339,
                    Constructor::construct(
                        (__tmp_339.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_69(
                    ParameterObject::bind(__tmp_339.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                )
            })
        };
    }
}
pub fn pop_heap_72(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    if (n > 0_isize) {
        swap(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((0_isize)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((n)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_340: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_340,
                    Constructor::construct(
                        (__tmp_340.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_70(
                    ParameterObject::bind(__tmp_340.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                )
            })
        };
    }
}
pub fn make_heap_73(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = (n / 2_isize);
        'loop_: while (i > 0_isize) {
            i.prefix_dec();
            {
                temporary!(__tmp_341: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_341,
                        Constructor::construct(
                            (__tmp_341.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_69(
                        ParameterObject::bind(__tmp_341.as_pointer()),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub fn make_heap_74(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = (n / 2_isize);
        'loop_: while (i > 0_isize) {
            i.prefix_dec();
            {
                temporary!(__tmp_342: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_342,
                        Constructor::construct(
                            (__tmp_342.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_70(
                        ParameterObject::bind(__tmp_342.as_pointer()),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub fn sort_heap_75(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_343: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_344: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_343,
                        Constructor::construct(
                            (__tmp_343.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_344,
                        Constructor::construct(
                            (__tmp_344.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_71(
                        ParameterObject::bind(__tmp_343.as_pointer()),
                        ParameterObject::bind(__tmp_344.as_pointer()),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_heap_76(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_345: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_346: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_345,
                        Constructor::construct(
                            (__tmp_345.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_346,
                        Constructor::construct(
                            (__tmp_346.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_72(
                        ParameterObject::bind(__tmp_345.as_pointer()),
                        ParameterObject::bind(__tmp_346.as_pointer()),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn is_heap_until_20(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = 1_isize;
        'loop_: while (i < n) {
            'for_body: {
                if libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*{
                                let __n: Value<isize> =
                                    Rc::new(RefCell::new(((i - 1_isize) / 2_isize)));
                                Subscripting::subscripting(
                                    ((first).clone()).bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                                .as_pointer()
                            }
                            .upgrade()
                            .deref())
                            .compare_chars(
                                (*{
                                    let __n: Value<isize> = Rc::new(RefCell::new((i)));
                                    Subscripting::subscripting(
                                        ((first).clone()).bind_lvalue_const(),
                                        __n.as_pointer().bind_lvalue_const(),
                                    )
                                    .as_pointer()
                                }
                                .upgrade()
                                .deref())
                                .chars(),
                            ),
                        )
                    }),
                ) {
                    {
                        let __n: Value<isize> = Rc::new(RefCell::new((i)));
                        Addition::addition(
                            (__return.clone()),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    };
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_heap_until_46(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = 1_isize;
        'loop_: while (i < n) {
            'for_body: {
                if (({
                    let __n: Value<isize> = Rc::new(RefCell::new(((i - 1_isize) / 2_isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .read())
                    < ({
                        let __n: Value<isize> = Rc::new(RefCell::new((i)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }
                    .read()))
                {
                    {
                        let __n: Value<isize> = Rc::new(RefCell::new((i)));
                        Addition::addition(
                            (__return.clone()),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    };
                    return;
                }
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_heap_19(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_348: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_349: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_347: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_347,
                ({
                    temporary!(
                        __tmp_348,
                        Constructor::construct(
                            (__tmp_348.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_349,
                        Constructor::construct(
                            (__tmp_349.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    is_heap_until_20(
                        __tmp_347.as_pointer(),
                        ParameterObject::bind(__tmp_348.as_pointer()),
                        ParameterObject::bind(__tmp_349.as_pointer()),
                    )
                })
            ))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn is_heap_45(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_351: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_352: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_350: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_350,
                ({
                    temporary!(
                        __tmp_351,
                        Constructor::construct(
                            (__tmp_351.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_352,
                        Constructor::construct(
                            (__tmp_352.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    is_heap_until_46(
                        __tmp_350.as_pointer(),
                        ParameterObject::bind(__tmp_351.as_pointer()),
                        ParameterObject::bind(__tmp_352.as_pointer()),
                    )
                })
            ))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn partial_sort_copy_18(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    out_last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let out_last = out_last.as_pointer();
    object!(middle, (RandomAccessIterator<Vec<i8>>), |middle| {
        Constructor::construct((middle.clone()), (((out).clone()).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out_last).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            match (
                (Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer(),
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ) {
                (__tmp_353, __tmp_354) => {
                    __tmp_353.write(({ (*__tmp_354.upgrade().deref()).clone() }));
                }
            };
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), ((middle.as_pointer()).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_355: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_356: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_355,
                Constructor::construct(
                    (__tmp_355.as_pointer()),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_356,
                Constructor::construct(
                    (__tmp_356.as_pointer()),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_73(
                ParameterObject::bind(__tmp_355.as_pointer()),
                ParameterObject::bind(__tmp_356.as_pointer()),
            )
        })
    };
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .compare_chars(
                            (*(Indirection::indirection(((out).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .chars(),
                        ),
                    )
                }),
            ) {
                match (
                    (Indirection::indirection(((out).clone()).bind_lvalue_const())).as_pointer(),
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ) {
                    (__tmp_357, __tmp_358) => {
                        __tmp_357.write(({ (*__tmp_358.upgrade().deref()).clone() }));
                    }
                };
                {
                    temporary!(__tmp_359: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_359,
                            Constructor::construct(
                                (__tmp_359.as_pointer()),
                                (((out).clone()).bind_lvalue_const(),)
                            )
                        );
                        sift_down_69(
                            ParameterObject::bind(__tmp_359.as_pointer()),
                            (({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64),
                            (({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    ((out).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64),
                        )
                    })
                };
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    {
        temporary!(__tmp_360: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_361: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_360,
                Constructor::construct(
                    (__tmp_360.as_pointer()),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_361,
                Constructor::construct(
                    (__tmp_361.as_pointer()),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            sort_heap_75(
                ParameterObject::bind(__tmp_360.as_pointer()),
                ParameterObject::bind(__tmp_361.as_pointer()),
            )
        })
    };
    Constructor::construct((__return.clone()), ((middle.as_pointer()).bind_rvalue(),));
    return;
}
pub fn partial_sort_copy_44(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    out_last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let out_last = out_last.as_pointer();
    object!(middle, (RandomAccessIterator<i32>), |middle| {
        Constructor::construct((middle.clone()), (((out).clone()).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out_last).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .write(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                );
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), ((middle.as_pointer()).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_362: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_363: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_362,
                Constructor::construct(
                    (__tmp_362.as_pointer()),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_363,
                Constructor::construct(
                    (__tmp_363.as_pointer()),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_74(
                ParameterObject::bind(__tmp_362.as_pointer()),
                ParameterObject::bind(__tmp_363.as_pointer()),
            )
        })
    };
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((out).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write(
                        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .read()),
                    );
                {
                    temporary!(__tmp_364: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_364,
                            Constructor::construct(
                                (__tmp_364.as_pointer()),
                                (((out).clone()).bind_lvalue_const(),)
                            )
                        );
                        sift_down_70(
                            ParameterObject::bind(__tmp_364.as_pointer()),
                            (({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64),
                            (({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    ((out).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64),
                        )
                    })
                };
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    {
        temporary!(__tmp_365: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_366: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_365,
                Constructor::construct(
                    (__tmp_365.as_pointer()),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_366,
                Constructor::construct(
                    (__tmp_366.as_pointer()),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            sort_heap_76(
                ParameterObject::bind(__tmp_365.as_pointer()),
                ParameterObject::bind(__tmp_366.as_pointer()),
            )
        })
    };
    Constructor::construct((__return.clone()), ((middle.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_39(__return: Ptr<Vec<i8>>, list: ParameterObject<CxxInitializerList<Vec<i8>>>) {
    let list = list.as_pointer();
    let mut result: Ptr<Vec<i8>> = ({ (*list.upgrade().deref()).begin() });
    {
        let mut it: Ptr<Vec<i8>> = ({ (*list.upgrade().deref()).begin() });
        'loop_: while ({ (it).clone() } != { ({ (*list.upgrade().deref()).end() }) }) {
            'for_body: {
                if libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*it.upgrade().deref())
                                .compare_chars((*result.upgrade().deref()).chars()),
                        )
                    }),
                ) {
                    result = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((*result.upgrade().deref()).clone());
    return;
}
pub fn min_65(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = list.as_pointer();
    let mut result: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
    {
        let mut it: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
        'loop_: while ({ (it).clone() } != { ({ (*list.upgrade().deref()).end() }) }) {
            'for_body: {
                if ({ (it.read()) } < { (result.read()) }) {
                    result = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    return (result.read());
}
pub fn minmax_41(
    __return: Ptr<(
        Value<LvalueRef<Const<Vec<i8>>>>,
        Value<LvalueRef<Const<Vec<i8>>>>,
    )>,
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    if libcc2rs::is_lt(
        ({
            StrongOrdering::from(
                (*b.upgrade().deref()).compare_chars((*a.upgrade().deref()).chars()),
            )
        }),
    ) {
        __return.write((
            Rc::new(RefCell::new(((b).clone()).bind_lvalue_const())),
            Rc::new(RefCell::new(((a).clone()).bind_lvalue_const())),
        ));
        return;
    }
    __return.write((
        Rc::new(RefCell::new(((a).clone()).bind_lvalue_const())),
        Rc::new(RefCell::new(((b).clone()).bind_lvalue_const())),
    ));
    return;
}
pub fn minmax_67(
    __return: Ptr<(Value<LvalueRef<Const<i32>>>, Value<LvalueRef<Const<i32>>>)>,
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    if ({ (b.read()) } < { (a.read()) }) {
        __return.write((
            Rc::new(RefCell::new(((b).clone()).bind_lvalue_const())),
            Rc::new(RefCell::new(((a).clone()).bind_lvalue_const())),
        ));
        return;
    }
    __return.write((
        Rc::new(RefCell::new(((a).clone()).bind_lvalue_const())),
        Rc::new(RefCell::new(((b).clone()).bind_lvalue_const())),
    ));
    return;
}
pub fn minmax_42(
    __return: Ptr<(Value<Vec<i8>>, Value<Vec<i8>>)>,
    list: ParameterObject<CxxInitializerList<Vec<i8>>>,
) {
    let list = list.as_pointer();
    let mut low: Ptr<Vec<i8>> = ({ (*list.upgrade().deref()).begin() });
    let mut high: Ptr<Vec<i8>> = ({ (*list.upgrade().deref()).begin() });
    {
        let mut it: Ptr<Vec<i8>> = ({ (*list.upgrade().deref()).begin() });
        'loop_: while ({ (it).clone() } != { ({ (*list.upgrade().deref()).end() }) }) {
            'for_body: {
                if libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*it.upgrade().deref()).compare_chars((*low.upgrade().deref()).chars()),
                        )
                    }),
                ) {
                    low = (it).clone();
                }
                if !(libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*it.upgrade().deref())
                                .compare_chars((*high.upgrade().deref()).chars()),
                        )
                    }),
                )) {
                    high = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((
        Rc::new(RefCell::new(({ (*low.upgrade().deref()).clone() }))),
        Rc::new(RefCell::new(({ (*high.upgrade().deref()).clone() }))),
    ));
    return;
}
pub fn minmax_68(
    __return: Ptr<(Value<i32>, Value<i32>)>,
    list: ParameterObject<CxxInitializerList<i32>>,
) {
    let list = list.as_pointer();
    let mut low: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
    let mut high: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
    {
        let mut it: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
        'loop_: while ({ (it).clone() } != { ({ (*list.upgrade().deref()).end() }) }) {
            'for_body: {
                if ({ (it.read()) } < { (low.read()) }) {
                    low = (it).clone();
                }
                if !({ (it.read()) } < { (high.read()) }) {
                    high = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    __return.write((
        Rc::new(RefCell::new((low.read()))),
        Rc::new(RefCell::new((high.read()))),
    ));
    return;
}
pub fn clamp_40(
    value: LvalueRef<Const<Vec<i8>>>,
    low: LvalueRef<Const<Vec<i8>>>,
    high: LvalueRef<Const<Vec<i8>>>,
) -> LvalueRef<Const<Vec<i8>>> {
    let value = value.const_cast();
    let low = low.const_cast();
    let high = high.const_cast();
    return LvalueRef::bind(
        if libcc2rs::is_lt(
            ({
                StrongOrdering::from(
                    (*value.upgrade().deref()).compare_chars((*low.upgrade().deref()).chars()),
                )
            }),
        ) {
            (low).clone()
        } else {
            (if libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*high.upgrade().deref()).compare_chars((*value.upgrade().deref()).chars()),
                    )
                }),
            ) {
                (high).clone()
            } else {
                (value).clone()
            })
        },
    );
}
pub fn clamp_66(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = value.const_cast();
    let low = low.const_cast();
    let high = high.const_cast();
    return LvalueRef::bind(if ({ (value.read()) } < { (low.read()) }) {
        (low).clone()
    } else {
        (if ({ (high.read()) } < { (value.read()) }) {
            (high).clone()
        } else {
            (value).clone()
        })
    });
}
pub fn min_element_35(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<Vec<i8>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .compare_chars(
                            (*(Indirection::indirection(
                                (result.as_pointer()).bind_lvalue_const(),
                            ))
                            .as_pointer()
                            .upgrade()
                            .deref())
                            .chars(),
                        ),
                    )
                }),
            ) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_61(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, (RandomAccessIterator<i32>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn minmax_element_36(
    __return: Ptr<(
        Value<RandomAccessIterator<Vec<i8>>>,
        Value<RandomAccessIterator<Vec<i8>>>,
    )>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(low, (RandomAccessIterator<Vec<i8>>), |low| {
        Constructor::construct((low.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<Vec<i8>>), |high| {
        Constructor::construct((high.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(it, (RandomAccessIterator<Vec<i8>>), |it| {
            Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .compare_chars(
                                (*(Indirection::indirection(
                                    (low.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref())
                                .chars(),
                            ),
                        )
                    }),
                ) {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (it.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !(libcc2rs::is_lt(
                    ({
                        StrongOrdering::from(
                            (*(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .compare_chars(
                                (*(Indirection::indirection(
                                    (high.as_pointer()).bind_lvalue_const(),
                                ))
                                .as_pointer()
                                .upgrade()
                                .deref())
                                .chars(),
                            ),
                        )
                    }),
                )) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (it.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    __return.write((
        Rc::new(RefCell::new(({ (*low.borrow()).clone() }))),
        Rc::new(RefCell::new(({ (*high.borrow()).clone() }))),
    ));
    return;
}
pub fn minmax_element_62(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(low, (RandomAccessIterator<i32>), |low| {
        Constructor::construct((low.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<i32>), |high| {
        Constructor::construct((high.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if (((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()))
                {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (it.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !(((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    < ((Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()))
                {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (it.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    __return.write((
        Rc::new(RefCell::new(({ (*low.borrow()).clone() }))),
        Rc::new(RefCell::new(({ (*high.borrow()).clone() }))),
    ));
    return;
}
pub fn lexicographical_compare_37(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                ((first1).clone()).bind_lvalue_const(),
                ((last1).clone()).bind_lvalue_const(),
            )) || (libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*(Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .compare_chars(
                            (*(Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .chars(),
                        ),
                    )
                }),
            )) {
                return true;
            }
            if libcc2rs::is_lt(
                ({
                    StrongOrdering::from(
                        (*(Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .compare_chars(
                            (*(Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref())
                            .chars(),
                        ),
                    )
                }),
            ) {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return false;
}
pub fn lexicographical_compare_63(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                ((first1).clone()).bind_lvalue_const(),
                ((last1).clone()).bind_lvalue_const(),
            )) || (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                return true;
            }
            if (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return false;
}
pub fn lexicographical_compare_three_way_77(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let comp: Value<std_compare_three_way> = Rc::new(RefCell::new(comp));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                ({
                    std_compare_three_way :: operator_call_1_class_std_basic_string_char__ref_class_std_basic_string_char__ref ( LvalueRef::bind(comp .as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , )
                }),
            ));
            if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                return (*order.borrow());
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return if NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        ) {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
pub fn lexicographical_compare_three_way_78(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    comp: std_compare_three_way,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let comp: Value<std_compare_three_way> = Rc::new(RefCell::new(comp));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                ({
                    std_compare_three_way::operator_call_1_int_ref_int_ref(
                        LvalueRef::bind(comp.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }),
            ));
            if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
                return (*order.borrow());
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return if NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        ) {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
pub fn lexicographical_compare_three_way_38(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    {
        temporary!(__tmp_367: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_368: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_369: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_370: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_367,
                Constructor::construct(
                    (__tmp_367.as_pointer()),
                    (((first1).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_368,
                Constructor::construct(
                    (__tmp_368.as_pointer()),
                    (((last1).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_369,
                Constructor::construct(
                    (__tmp_369.as_pointer()),
                    (((first2).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_370,
                Constructor::construct(
                    (__tmp_370.as_pointer()),
                    (((last2).clone()).bind_lvalue_const(),)
                )
            );
            lexicographical_compare_three_way_77(
                ParameterObject::bind(__tmp_367.as_pointer()),
                ParameterObject::bind(__tmp_368.as_pointer()),
                ParameterObject::bind(__tmp_369.as_pointer()),
                ParameterObject::bind(__tmp_370.as_pointer()),
                <std_compare_three_way>::default(),
            )
        });
    };
}
pub fn lexicographical_compare_three_way_64(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> libcc2rs::StrongOrdering {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    {
        temporary!(__tmp_371: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_372: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_373: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_374: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_371,
                Constructor::construct(
                    (__tmp_371.as_pointer()),
                    (((first1).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_372,
                Constructor::construct(
                    (__tmp_372.as_pointer()),
                    (((last1).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_373,
                Constructor::construct(
                    (__tmp_373.as_pointer()),
                    (((first2).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_374,
                Constructor::construct(
                    (__tmp_374.as_pointer()),
                    (((last2).clone()).bind_lvalue_const(),)
                )
            );
            lexicographical_compare_three_way_78(
                ParameterObject::bind(__tmp_371.as_pointer()),
                ParameterObject::bind(__tmp_372.as_pointer()),
                ParameterObject::bind(__tmp_373.as_pointer()),
                ParameterObject::bind(__tmp_374.as_pointer()),
                <std_compare_three_way>::default(),
            )
        });
    };
}pub fn vector_rbegin_33 ( self_: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_375: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char___ptr__std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_375 = Rc::new(RefCell::new(((*self_.upgrade().deref()) ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn vector_rbegin_59(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_376: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_376 = Rc::new(RefCell::new(((*self_.upgrade().deref()) ).end() )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i64>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i64>) > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type IndirectionResult = LvalueRef<(Value<i32>, Value<i64>)>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<(Value<i32>, Value<i64>)> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_hash_int_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____long___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_hash_iterator_std_pair_const_int__long___false_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
