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
pub struct std_identity {}
impl std_identity {
    pub fn operator_call_1_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i8>,
    ) -> LvalueRef<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
    pub fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        return LvalueRef::bind((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_equal_to {}
impl std_ranges_equal_to {
    pub fn operator_call_1_char_ref_char_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i8>,
        u_: LvalueRef<i8>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        return { (t_.read()) as i32 } == { (u_.read()) as i32 };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_sentinel_t {}
thread_local!(
    pub static default_sentinel_0: Value<std_default_sentinel_t> =
        Rc::new(RefCell::new(<std_default_sentinel_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_unreachable_sentinel_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_in_place_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { #[offset(0)] #[byte_size(1)] pub __base : std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ , #[offset(0)] #[byte_size(1)] pub __base_1 : std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ , #[offset(0)] #[byte_size(1)] pub __base_2 : std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ , #[offset(0)] #[byte_size(16)] _M_current : std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , #[offset(16)] _M_length : i64 , }
impl std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); field!(this, __base_1).write(<std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); field!(this, __base_2).write(<std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_1(field_ptr!(this, _M_current)) ;
field!(this, _M_length).write(0_i64 ); } pub  fn constructor_2(this: Ptr<Self>, mut i_: std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , mut n_: i64 , ) { field!(this, __base).write(<std___detail___counted_iter_value_type_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); field!(this, __base_1).write(<std___detail___counted_iter_concept_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); field!(this, __base_2).write(<std___detail___counted_iter_cat_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >::default() ); field!(this, _M_current).write((i_ ).clone() ); field!(this, _M_length).write(n_ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } } pub fn base_5 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >> { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!(this , _M_current) ) ;
} pub fn count ( this: LvalueRef<Const<Self>> , ) -> i64 { let this = this.const_cast(); return field!(this , _M_length).read() ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<i32 > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( (  { std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ).as_pointer() ) ;
} pub fn operator_deref_9 ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } return LvalueRef ::bind ( (  { std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ).as_pointer() ) ;
} pub fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ :: operator_inc_8 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
field!(this , _M_length) .with_mut(|__v| { __v. prefix_dec (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
            field_ptr!(this, base_),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        Constructor::construct(
            __return.clone(),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        object!(position, RandomAccessIterator<i32>, |position| {
            Constructor::construct(
                position.clone(),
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
    }    pub fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_pointer();
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = (  * this .upgrade().deref()   ).clone() ;
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return old;
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { #[offset(0)] #[byte_size(16)] base_ : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , }
impl std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_1(field_ptr!(this, base_)) ;
} pub  fn constructor_2(this: Ptr<Self>, mut base: std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , ) { field!(this, base_).write((base ).clone() ); } pub fn base ( this: LvalueRef<Const<Self>> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this = this.const_cast(); return field!(this , base_).cloned() ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); let position : Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(field!(this , base_).cloned() )) ;
;
;
std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_dec_11 ( LvalueRef::bind(position .as_pointer() ) , ) ;
return LvalueRef ::bind ( (  { std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this = this.as_pointer(); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator :: operator_dec_11 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) }   )).bind_lvalue_const(), (temporary!(__tmp_1,   { std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) }   )).bind_lvalue_const())
    };
}
pub fn operator_eq_2(
    a: LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>,
    b: LvalueRef<Const<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::base ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::base ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_3(
                LvalueRef::bind(__tmp_2.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        }
    };
}
pub fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            temporary!(__tmp_5, {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((b ).clone()) , __tmp_5.as_pointer() , )
            }),
            temporary!(__tmp_7, {
                std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind((a ).clone()) , __tmp_7.as_pointer() , )
            }),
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
pub fn make_reverse_iterator_5(
    it: ParameterObject<RandomAccessIterator<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let it = it.as_pointer();
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_8, Constructor::construct( __tmp_8.as_pointer() , (((it ).clone()).bind_lvalue_const(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}pub fn make_reverse_iterator_6 ( mut it : std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
    return {
        let __v: Value<std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_2(__v.as_pointer(), (it ).clone() ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: RandomAccessIterator<i32>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    fn __concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_pointer();
        Constructor::construct(field_ptr!(this, base_), (((base).clone()).bind_rvalue(),));
    }
    pub fn base_6(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, base_));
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
pub fn operator_sub_7(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(__r.as_pointer(), ((  { std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind((a ).clone()) , ) }   ).const_cast() ).bind_lvalue_const(), ((  { std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind((b ).clone()) , ) }   ).const_cast() ).bind_lvalue_const());
        __r.as_pointer().read()
    };
}
pub fn make_move_iterator_8(
    it: ParameterObject<RandomAccessIterator<i32>>,
) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    let it = it.as_pointer();
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_9, Constructor::construct( __tmp_9.as_pointer() , (((it ).clone()).bind_rvalue(),)) )) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_int_ {}
impl std_less_int_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
pub fn __invoke_9(__return: Ptr<CxxVector<i32>>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(Ptr<CxxVector<i32>>)>(0)
                .call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(__return: Ptr<CxxVector<i64>>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(Ptr<CxxVector<i64>>)>(0)
                .call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: LvalueRef<FnPtr<Generic>>,
    args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ,) -> i32 >(0) .call ( {  *args.upgrade().deref()   } , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_12(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    f: LvalueRef<FnPtr<Generic>>,
) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(Ptr<std_set_int__std_less_int___std_allocator_int__>)>(0)
                .call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(f: LvalueRef<std_identity>, args: LvalueRef<i8>) -> LvalueRef<i8> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_char_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(
    f: LvalueRef<std_ranges_equal_to>,
    args_1: LvalueRef<i8>,
    args_2: LvalueRef<i8>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_equal_to::operator_call_1_char_ref_char_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    __return: Ptr<Vec<i8>>,
    f: LvalueRef<FnPtr<Generic>>,
    args: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(Ptr< Vec<i8> > ,std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ,)>(0) .call ( __return.clone() , { ( *args.upgrade().deref()  ).clone()  } , )
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(__return: Ptr<CxxVector<Vec<i8>>>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(Ptr<CxxVector<Vec<i8>>>)>(0)
                .call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_17(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return LvalueRef::bind(
            ({
                std_identity::operator_call_1_int_ref(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args).clone()),
                )
            })
            .as_pointer(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_18(f: LvalueRef<Ptr<FnPtr<fn(i32) -> bool>>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            reference_wrapper_operator_Call_19(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        }) as bool;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_20(f: LvalueRef<FnPtr<fn(i32) -> bool>>, args: LvalueRef<i32>) -> bool {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_21(
    f: LvalueRef<Const<FnPtr<Generic>>>,
    args: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
) -> i32 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return {
            ({ ( *f.upgrade().deref()  ).clone() }) .spec::<fn(std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ ,) -> i32 >(0) .call ( {  *args.upgrade().deref()   } , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap_4(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
    pub fn swap_5(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<std_tuple__>>) {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
    }
}
pub fn __cpp2rust_apply_22(
    __return: Ptr<CxxVector<i32>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_9(__return.clone(), LvalueRef::bind((f).clone()))
    };
    return;
}
pub fn __cpp2rust_apply_23(
    __return: Ptr<CxxVector<i64>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_10(__return.clone(), LvalueRef::bind((f).clone()))
    };
    return;
}
pub fn __cpp2rust_apply_24(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_12(__return.clone(), LvalueRef::bind((f).clone()))
    };
    return;
}
pub fn __cpp2rust_apply_25(
    __return: Ptr<CxxVector<Vec<i8>>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_16(__return.clone(), LvalueRef::bind((f).clone()))
    };
    return;
}
pub fn apply_26(
    __return: Ptr<CxxVector<i32>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_22(
            __return.clone(),
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    };
    return;
}
pub fn apply_27(
    __return: Ptr<CxxVector<i64>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_23(
            __return.clone(),
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    };
    return;
}
pub fn apply_28(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_24(
            __return.clone(),
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    };
    return;
}
pub fn apply_29(
    __return: Ptr<CxxVector<Vec<i8>>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_25(
            __return.clone(),
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_30(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_31(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_tree_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_tree_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_int_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_32(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_tree_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_33(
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
pub fn __cpp2rust_same_allocator_34(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_35(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_36(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_37(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __to_unsigned_like_38(mut t_: i64) -> u64 {
    return t_ as u64;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::begin(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_long__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i64>>,
        t_: LvalueRef<CxxVector<i64>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_iota_view_int__int_::begin(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_chunk_view_std_ranges_iota_view_int__int__::begin_5(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int__>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_chunk_view_std_ranges_iota_view_int__int__::begin_5(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(t_ , __base) ) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_char_::begin_5(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::begin ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_char_::begin_6(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::begin ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::begin_6 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref() -> bool
    {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_set_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_basic_string_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_iota_view_int__int_::end_9(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_long__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i64>>,
        t_: LvalueRef<CxxVector<i64>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_iota_view_int__int_::end_9(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_chunk_view_std_ranges_iota_view_int__int__::end_7(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int__>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return {
                    std_ranges_chunk_view_std_ranges_iota_view_int__int__::end_7(LvalueRef::bind(
                        (t_).clone(),
                    ))
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_set_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(t_ , __base) ) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<
            std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_char_::end_7(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_char_::end_8(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::end ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_iota_view_int__int__ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_single_view_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::size ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> u32 {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_iota_view_int__int_::size(LvalueRef::bind((t_).clone())) };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return { std_ranges_single_view_char_::size() };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_single_view_char_>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                return { std_ranges_single_view_char_::size() };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
impl std_ranges___access__Empty {
    fn _S_noexcept_1_class_std_ranges_single_view_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_single_view_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_single_view_char_>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return {
                std_ranges_view_interface_std_ranges_single_view_char__::empty_7(LvalueRef::bind(
                    field_ptr!(t_, __base),
                ))
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_39: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_40: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_41: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_42: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_43: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_tuple____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_iota_view_int__int__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_chunk_view_std_ranges_iota_view_int__int___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_single_view_char__ {}
impl std_ranges_view_interface_std_ranges_single_view_char__ {
    fn _M_derived_1(this: LvalueRef<Self>) -> LvalueRef<std_ranges_single_view_char_> {
        let this = this.as_pointer();
        const _: () = assert!(true, "derived_from<_Derived, view_interface<_Derived>>");;
        const _: () = assert!(true, "view<_Derived>");;
        return LvalueRef::bind(
            ((this).clone()).derived_ptr::<std_ranges_single_view_char_>(offset_of_field!(
                std_ranges_single_view_char_,
                __base
            )),
        );
    }
    pub fn empty_7(this: LvalueRef<Self>) -> bool {
        let this = this.as_pointer();
        return ({
            std_ranges___access__Size::operator_call_2_class_std_ranges_single_view_char__ref(
                LvalueRef::bind(size_41.with(|v| v.as_pointer())),
                LvalueRef::bind(
                    ({
                        std_ranges_view_interface_std_ranges_single_view_char__::_M_derived_1(
                            LvalueRef::bind(this.clone()),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) == 0_usize;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
thread_local!(
    pub static cbegin_44: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_45: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
impl std_ranges___advance_fn {
    pub fn operator_call_1_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        mut n_: i64,
    ) {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            std_ranges_iota_view_int__int___Iterator::operator_add_assign(
                LvalueRef::bind((it_).clone()),
                n_ as isize,
            );
        }
    }
    pub fn operator_call_2_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        bound_: std_ranges_iota_view_int__int___Iterator,
    ) {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        let bound_: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(bound_));
        {
            MoveAssignable::move_assign(
                ((it_).clone()).bind_lvalue(),
                (bound_.as_pointer()).bind_rvalue(),
            )
            .as_pointer();
        }
    }
    pub fn operator_call_3_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<std_ranges_iota_view_int__int___Iterator>,
        mut n_: i64,
        bound_: std_ranges_iota_view_int__int___Iterator,
    ) -> i64 {
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        let bound_: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(bound_));
        {
            let mut diff_: isize = {
                operator_sub_46(
                    LvalueRef::bind(bound_.as_pointer()),
                    LvalueRef::bind((it_).clone()),
                )
            };
            if diff_ == 0_isize {
                return n_;
            } else if if diff_ > 0_isize {
                (n_ as isize) >= diff_
            } else {
                (n_ as isize) <= diff_
            } {
                std_ranges___advance_fn :: operator_call_2_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (it_ ).clone() ) , {  *bound_.borrow()   } , ) ;
                return ((n_ as isize) - diff_) as i64;
            } else if n_ != 0_i64 {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn :: operator_call_1_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (it_ ).clone() ) , n_ , ) ;
                return 0_i64;
            } else {
                std::hint::cold_path();
                return 0_i64;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static advance_47: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___distance_fn {}
impl std_ranges___distance_fn {
    pub fn operator_call_3_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >,
    ) -> i64 {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return ({
                std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(size_41.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_3_const_class_std_ranges_iota_view_int__int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Const<std_ranges_iota_view_int__int_>>,
    ) -> i64 {
        let this = this.const_cast();
        let r_ = r_.const_cast();
        {
            return ({
                std_ranges___access__Size :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(size_41.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
            }) as i64;
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static distance_48: Value<std_ranges___distance_fn> =
        Rc::new(RefCell::new(<std_ranges___distance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_49: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > , }
impl std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { value : Ptr::<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { #[offset(0)] #[byte_size(8)] pub value : Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > , }
impl std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { { std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { value : Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_construct_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____ ( this: LvalueRef<Self> , args: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, ) { let this = this.as_pointer(); let args = args.as_pointer(); field!(field!(this , _M_payload), value) .write( { Ptr::alloc( ( *args.upgrade().deref()  ).clone() )  } ) ;
field!(this , _M_engaged) .write( true ) ;
} }
impl Default for std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { #[offset(0)] #[byte_size(8)] pub _M_payload : std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , #[offset(8)] pub _M_engaged : bool , }
impl std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { { std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { _M_payload : <std___cpp2rust_optional_storage_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , _M_engaged : false , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_is_engaged ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return field!(field!(this , _M_payload), _M_engaged).read() ;
} pub fn _M_get ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > { let this = this.const_cast(); return LvalueRef ::bind ( field!(field!(field!(this , _M_payload), _M_payload), value).cloned() ) ;
} pub fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
field!(field!(field!(this , _M_payload), _M_payload), value) .write( Ptr::<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_>::null() ) ;
field!(field!(this , _M_payload), _M_engaged) .write( false ) ;
} }
impl Destructible for std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { #[offset(0)] #[byte_size(16)] pub _M_payload : std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn _M_reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
field!(field!(field!(this , _M_payload), _M_payload), value) .write( Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator>::null() ) ;
field!(field!(this , _M_payload), _M_engaged) .write( false ) ;
} }
impl Destructible for std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(field!(this , _M_payload), _M_payload), value).cloned() .delete() ;
} }
impl Default for std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { _M_payload : <std___cpp2rust_optional_payload_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
thread_local!(
    pub static __is_span_50: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_span_51: Value<bool> = Rc::new(RefCell::new(false));
);
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, mut i_: std_ranges_iota_view_int__int___Iterator , mut s_: std_ranges_iota_view_int__int___Iterator , ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(i_ ); field!(this, _M_end).write(s_ ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_52: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_
{}
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: u64) {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(4)] _M_begin : std_ranges_iota_view_int__int___Iterator , #[offset(4)] #[byte_size(4)] _M_end : std_ranges_iota_view_int__int___Iterator , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_ , }
impl std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(<std_ranges_iota_view_int__int___Iterator >::default() ); field!(this, _M_end).write(<std_ranges_iota_view_int__int___Iterator >::default() ); std_ranges_subrange_std_ranges_iota_view_int__int___Iterator___Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_begin).read() ;
} pub fn end ( this: LvalueRef<Const<Self>> , ) -> std_ranges_iota_view_int__int___Iterator { let this = this.const_cast(); return field!(this , _M_end).read() ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); { return   { __to_unsigned_like_38 (   ( { operator_sub_46 ( LvalueRef ::bind ( field_ptr!(this , _M_end) ) , LvalueRef ::bind ( field_ptr!(this , _M_begin) ) , ) } ) as i64   , ) }   ;
} panic!("ub: non-void function does not return a value") } }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub  fn constructor_2_1(this: Ptr<Self>, i_: ParameterObject<RandomAccessIterator<i8> >, s_: ParameterObject<RandomAccessIterator<i8> >, ) { let i_ = i_.as_pointer(); let s_ = s_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct( field_ptr!(this, _M_begin) , (((i_ ).clone()).bind_rvalue(),)) ;
Constructor::construct( field_ptr!(this, _M_end) , (((s_ ).clone()).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} }
thread_local!(
    static _S_store_size_53: Value<bool> = Rc::new(RefCell::new(
        (((true) as std_ranges_subrange_kind) == std_ranges_subrange_kind_sized) && (!(true)),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_
{}
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ { pub  fn constructor_1(this: Ptr<Self>, mut _a0: u64 , ) { } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , #[offset(0)] #[byte_size(8)] _M_begin : RandomAccessIterator<i8> , #[offset(8)] #[byte_size(8)] _M_end : RandomAccessIterator<i8> , #[offset(0)] #[byte_size(1)] _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_ , }
impl std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); field!(this, _M_begin).write(RandomAccessIterator::default() ); field!(this, _M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char_____Size_unsigned_long__false_::constructor_1(field_ptr!(this, _M_size), 0_u64 ) ;
} pub fn begin_8 ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_begin) ).bind_lvalue_const(),)) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<i8> > , ) { let this = this.const_cast(); Constructor::construct( __return.clone() , ((field_ptr!(this , _M_end) ).bind_lvalue_const(),)) ;
return ;
;
} }
pub fn get_54(
    __return: Ptr<RandomAccessIterator<i8>>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = r_.as_pointer();
    {
        {
            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind((r_ ).clone()) , __return.clone() , )
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn get_55(
    __return: Ptr<RandomAccessIterator<i8>>,
    r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >,
) {
    let r_ = r_.as_pointer();
    {
        {
            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind((r_ ).clone()) , __return.clone() , )
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static __is_subrange_56: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___find_if_fn {}
impl std_ranges___find_if_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        pred_: Ptr<FnPtr<fn(i32) -> bool>>,
        proj_: std_identity,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<Ptr<FnPtr<fn(i32) -> bool>>> = Rc::new(RefCell::new(pred_));
        let proj_: Value<std_identity> = Rc::new(RefCell::new(proj_));
        'loop_: while (NotEqualComparable::is_not_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        )) && (!(({
            __invoke_18(
                LvalueRef::bind(pred_.as_pointer()),
                LvalueRef::bind(
                    ({
                        __invoke_17(
                            LvalueRef::bind(proj_.as_pointer()),
                            LvalueRef::bind(
                                (Indirection::indirection(((first_).clone()).bind_lvalue_const()))
                                    .as_pointer(),
                            ),
                        )
                    })
                    .as_pointer(),
                ),
            )
        }) as bool))
        {
            PrefixIncrement::prefix_increment(((first_).clone()).bind_lvalue()).as_pointer();
        }
        Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
        return;
    }
}
thread_local!(
    pub static find_if_57: Value<std_ranges___find_if_fn> =
        Rc::new(RefCell::new(<std_ranges___find_if_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___search_fn {}
impl std_ranges___search_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_ptr_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , first1_ : ParameterObject<RandomAccessIterator<i8> > , last1_ : ParameterObject<RandomAccessIterator<i8> > , mut first2_ : Ptr< i8 > , mut last2_ : Ptr< i8 > , pred_ : std_ranges_equal_to , proj1_ : std_identity , proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let first1_ = first1_.as_pointer();
        let last1_ = last1_.as_pointer();
        let this = this.const_cast();
        let pred_: Value<std_ranges_equal_to> = Rc::new(RefCell::new(pred_));
        let proj1_: Value<std_identity> = Rc::new(RefCell::new(proj1_));
        let proj2_: Value<std_identity> = Rc::new(RefCell::new(proj2_));
        if (Cpp17EqualityComparable::is_equal(
            ((first1_).clone()).bind_lvalue_const(),
            ((last1_).clone()).bind_lvalue_const(),
        )) || ({ (first2_).clone() } == { (last2_).clone() })
        {
            {
                temporary!(__tmp_10: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                return {
                    let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_10, Constructor::construct( __tmp_10.as_pointer() , (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_11, Constructor::construct( __tmp_11.as_pointer() , (((first1_ ).clone()).bind_lvalue_const(),)) )) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            };
        }
        'loop_: while true {
            'loop_: while true {
                if Cpp17EqualityComparable::is_equal(
                    ((first1_).clone()).bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_12: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_13: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_12, Constructor::construct( __tmp_12.as_pointer() , (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_13, Constructor::construct( __tmp_13.as_pointer() , (((first1_ ).clone()).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if {
                    __invoke_14(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_13(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first1_).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_13(
                                    LvalueRef::bind(proj2_.as_pointer()),
                                    LvalueRef::bind((first2_).clone()),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                } {
                    break;
                }
                PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue()).as_pointer();
            }
            object!(cur1_, RandomAccessIterator<i8>, |cur1_| {
                Constructor::construct(cur1_.clone(), (((first1_).clone()).bind_lvalue_const(),))
            });
            let mut cur2_: Ptr<i8> = (first2_).clone();
            'loop_: while true {
                if { (*cur2_.prefix_inc()).clone() } == { (last2_).clone() } {
                    {
                        temporary!(__tmp_14: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_15: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_14, Constructor::construct( __tmp_14.as_pointer() , (((first1_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_15, Constructor::construct( __tmp_15.as_pointer() , ((PrefixIncrement::prefix_increment((cur1_ .as_pointer() ).bind_lvalue()).as_pointer() ).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if Cpp17EqualityComparable::is_equal(
                    (PrefixIncrement::prefix_increment((cur1_.as_pointer()).bind_lvalue())
                        .as_pointer())
                    .bind_lvalue_const(),
                    ((last1_).clone()).bind_lvalue_const(),
                ) {
                    {
                        temporary!(__tmp_16: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_17: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        return {
                            let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_16, Constructor::construct( __tmp_16.as_pointer() , ((cur1_ .as_pointer() ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_17, Constructor::construct( __tmp_17.as_pointer() , ((cur1_ .as_pointer() ).bind_lvalue_const(),)) )) ) ;
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                    };
                }
                if !(({
                    __invoke_14(
                        LvalueRef::bind(pred_.as_pointer()),
                        LvalueRef::bind(
                            ({
                                __invoke_13(
                                    LvalueRef::bind(proj1_.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            (cur1_.as_pointer()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(
                            ({
                                __invoke_13(
                                    LvalueRef::bind(proj2_.as_pointer()),
                                    LvalueRef::bind((cur2_).clone()),
                                )
                            })
                            .as_pointer(),
                        ),
                    )
                }) as bool)
                {
                    PrefixIncrement::prefix_increment(((first1_).clone()).bind_lvalue())
                        .as_pointer();
                    break;
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______class_std_ranges_single_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( this: LvalueRef<Const<Self>> , r1_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >, r2_: LvalueRef<std_ranges_single_view_char_ >, mut pred_ : std_ranges_equal_to , mut proj1_ : std_identity , mut proj2_ : std_identity , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r1_ = r1_.as_pointer();
        let r2_ = r2_.as_pointer();
        {
            temporary!(__tmp_18: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_19: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                let __object = (this).clone();
                temporary!(__tmp_18, std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_18.as_pointer() , LvalueRef ::bind ( (r1_ ).clone() ) , ) );
                temporary!(__tmp_19, std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_19.as_pointer() , LvalueRef ::bind ( (r1_ ).clone() ) , ) );
                std_ranges___search_fn :: operator_call_1_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char____char_ptr_char_ptr_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_18.as_pointer()) , ParameterObject::bind(__tmp_19.as_pointer()) ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r2_ ).clone() ) , ) }   , pred_ , proj1_ , proj2_ , )
            };
        };
    }
}
thread_local!(
    pub static search_58: Value<std_ranges___search_fn> =
        Rc::new(RefCell::new(<std_ranges___search_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box_std_tuple___ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_tuple__,
}
impl std_ranges___detail___box_std_tuple___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(*t_.upgrade().deref());
    }
}
impl Default for std_ranges___detail___box_std_tuple___ {
    fn default() -> Self {
        {
            std_ranges___detail___box_std_tuple___ {
                _M_value: <std_tuple__>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(lambda! ( Generic , {} , | part : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , | -> i32 { let part : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(part)) ;
let mut sum : i32 = 0 ;
;
;
{ ;
let __begin0 : Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(part .as_pointer() ) , ) }   )) ;
;
;
let __end0 : Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(part .as_pointer() ) , ) }   )) ;
;
;
'loop_: while ! (   { operator_eq_59 ( LvalueRef ::bind ( __begin0 .as_pointer() ) , LvalueRef ::bind ( __end0 .as_pointer() ) , ) }   ) { 'for_body: { let mut x : i32 =   { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) }   ;
;
;
sum += x ;
} std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
} } return sum ;
} ) );
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<FnPtr<Generic>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box_char_ {
    #[offset(0)]
    _M_value: i8,
}
impl std_ranges___detail___box_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i8>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write(t_.read());
    }
    pub fn operator_arrow_16(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return field_ptr!(this, _M_value);
    }
    pub fn operator_arrow_17(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field_ptr!(this, _M_value);
    }
}
impl Default for std_ranges___detail___box_char_ {
    fn default() -> Self {
        { std_ranges___detail___box_char_ { _M_value: 0_i8 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<Generic>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(lambda! ( Generic , {} , | __return: Ptr< Vec<i8> > , word : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , | { let word : Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(word)) ;
{ temporary!(__tmp_20: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_21: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_22: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_20,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(word .as_pointer() ) , __tmp_20.as_pointer() , ) }   ); temporary!(__tmp_21,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(word .as_pointer() ) , __tmp_21.as_pointer() , ) }   ); temporary!(__tmp_22 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); basic_string_construct_60 ( __return.clone() , ParameterObject::bind(__tmp_20.as_pointer()) , ParameterObject::bind(__tmp_21.as_pointer()) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , ) }   } ;
return ;
;
} ) );
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<Generic>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<Generic>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<FnPtr<Generic>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
            {
                return (x % 2) != 0;
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> bool>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> bool>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_single_view_std_tuple___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_std_tuple____,
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_ranges___detail___box_std_tuple___,
}
impl std_ranges_single_view_std_tuple___ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<std_tuple__>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default());
        std_ranges___detail___box_std_tuple___::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
}
impl Default for std_ranges_single_view_std_tuple___ {
    fn default() -> Self {
        {
            std_ranges_single_view_std_tuple___ {
                __base: <std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default(),
                _M_value: <std_ranges___detail___box_std_tuple___>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_single_view_char_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_single_view_char__,
    #[offset(0)]
    #[byte_size(1)]
    _M_value: std_ranges___detail___box_char_,
}
impl std_ranges_single_view_char_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<i8>) {
        let t_ = t_.as_pointer();
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_single_view_char__>::default());
        std_ranges___detail___box_char_::constructor_3(
            field_ptr!(this, _M_value),
            RvalueRef::bind((t_).clone()),
        );
    }
    pub fn begin_5(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return { std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) };
    }
    pub fn begin_6(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return { std_ranges_single_view_char_::data_11(LvalueRef::bind(this.clone())) };
    }
    pub fn end_7(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return ({ std_ranges_single_view_char_::data_10(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn end_8(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return ({ std_ranges_single_view_char_::data_11(LvalueRef::bind(this.clone())) })
            .offset((1) as isize);
    }
    pub fn size() -> usize {
        return 1_usize;
    }
    pub fn data_10(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_ranges___detail___box_char_::operator_arrow_16(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
    pub fn data_11(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_ranges___detail___box_char_::operator_arrow_17(LvalueRef::bind(field_ptr!(
                this, _M_value
            )))
        };
    }
}
impl Default for std_ranges_single_view_char_ {
    fn default() -> Self {
        {
            std_ranges_single_view_char_ {
                __base: <std_ranges_view_interface_std_ranges_single_view_char__>::default(),
                _M_value: <std_ranges___detail___box_char_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___iota_view_iter_cat_int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Sentinel {
    #[offset(0)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int___Sentinel {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_ranges_iota_view_int__int___Sentinel {
    fn default() -> Self {
        { std_ranges_iota_view_int__int___Sentinel { _M_bound: 0_i32 } }
    }
}
pub fn operator_eq_59(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return { field!(x_, _M_value).read() } == { field!(y_, _M_value).read() };
}
pub fn operator_cmp_61(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &(field!(x_, _M_value).read()),
        &(field!(y_, _M_value).read()),
    ));
}
pub fn operator_add_62(
    i_: std_ranges_iota_view_int__int___Iterator,
    mut n_: isize,
) -> std_ranges_iota_view_int__int___Iterator {
    let i_: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(i_));
    std_ranges_iota_view_int__int___Iterator::operator_add_assign(
        LvalueRef::bind(i_.as_pointer()),
        n_,
    );
    return *i_.borrow();
}
pub fn operator_sub_46(
    x_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
) -> isize {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    {
        {
            return { field!(x_, _M_value).read() as isize } - {
                field!(y_, _M_value).read() as isize
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_iota_view_int__int___Iterator {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges___detail___iota_view_iter_cat_int_,
    #[offset(0)]
    _M_value: i32,
}
impl std_ranges_iota_view_int__int___Iterator {
    fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut value_: i32) {
        field!(this, __base).write(<std_ranges___detail___iota_view_iter_cat_int_>::default());
        field!(this, _M_value).write(value_);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, _M_value).read();
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_pointer();
        field!(this, _M_value).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.as_pointer();
        let mut tmp_: std_ranges_iota_view_int__int___Iterator = *this.upgrade().deref();
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind((this).clone()));
        return tmp_;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n_: isize,
    ) -> LvalueRef<std_ranges_iota_view_int__int___Iterator> {
        let this = this.as_pointer();
        {
            field!(this, _M_value)
                .write({ ((field!(this, _M_value).read() as isize) + n_) as i32 });
        }
        return LvalueRef::bind((this).clone());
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
        {
            std_ranges_iota_view_int__int___Iterator {
                __base: <std_ranges___detail___iota_view_iter_cat_int_>::default(),
                _M_value: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_iota_view_int__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_iota_view_int__int__,
    #[offset(0)]
    _M_value: i32,
    #[offset(4)]
    _M_bound: i32,
}
impl std_ranges_iota_view_int__int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, mut value_: i32, mut bound_: i32) {
        field!(this, __base)
            .write(<std_ranges_view_interface_std_ranges_iota_view_int__int__>::default());
        field!(this, _M_value).write(value_);
        field!(this, _M_bound).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_value).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_9(this: LvalueRef<Const<Self>>) -> std_ranges_iota_view_int__int___Iterator {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_iota_view_int__int___Iterator> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int___Iterator::constructor_2(
                __v.as_pointer(),
                field!(this, _M_bound).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        {
            return (field!(this, _M_bound).read() as u32)
                .wrapping_sub(field!(this, _M_value).read() as u32);
        }
        panic!("ub: non-void function does not return a value")
    }
}
impl Default for std_ranges_iota_view_int__int_ {
    fn default() -> Self {
        {
            std_ranges_iota_view_int__int_ {
                __base: <std_ranges_view_interface_std_ranges_iota_view_int__int__>::default(),
                _M_value: 0_i32,
                _M_bound: 0_i32,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Single {}
impl std_ranges_views__Single {
    pub fn operator_call_1_class_std_tuple__(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<std_tuple__>,
    ) -> std_ranges_single_view_std_tuple___ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_std_tuple___> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_std_tuple___::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i8>,
    ) -> std_ranges_single_view_char_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        return {
            let __v: Value<std_ranges_single_view_char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_single_view_char_::constructor_3(
                __v.as_pointer(),
                RvalueRef::bind((e_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static single_63: Value<std_ranges_views__Single> =
        Rc::new(RefCell::new(<std_ranges_views__Single>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Iota {}
impl std_ranges_views__Iota {
    pub fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<i32>,
        f_: RvalueRef<i32>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.const_cast();
        let e_ = e_.as_pointer();
        let f_ = f_.as_pointer();
        return {
            let __v: Value<std_ranges_iota_view_int__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_iota_view_int__int_::constructor_3(__v.as_pointer(), e_.read(), f_.read());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static iota_64: Value<std_ranges_views__Iota> =
        Rc::new(RefCell::new(<std_ranges_views__Iota>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_
{}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector___ >::default() );
        field!(this, _M_args).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector___ , #[offset(0)] #[byte_size(1)] pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {
    pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_vector____class_std_ranges_iota_view_int__int_(
        __return: Ptr<CxxVector<i32>>,
        self__: RvalueRef<
            std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__,
        >,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let self__ = self__.as_pointer();
        let r_ = r_.as_pointer();
        let forwarder_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {
                let r_: Ptr<std_ranges_iota_view_int__int_> = (r_).clone();
            },
            |__return: Ptr<CxxVector<i32>>| {
                {
                    temporary!(__tmp_23: Value<std_ranges___detail__To2_std_vector_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_ranges___detail__To2_std_vector_ :: operator_call_1_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(<std_ranges___detail__To2_std_vector_ >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , )
                };
                return;
            }
        )));
        {
            apply_26(
                __return.clone(),
                LvalueRef::bind(forwarder_.as_pointer()),
                RvalueRef::bind(field_ptr!(self__, _M_args)),
            )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , ) { field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long_____ >::default() ); field!(this, _M_args).write(<std_tuple__ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long_____ , #[offset(0)] #[byte_size(1)] pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ { pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_long______class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( __return: Ptr< CxxVector<i64> > , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ >, r_: RvalueRef<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) { let self__ = self__.as_pointer(); let r_ = r_.as_pointer(); let forwarder_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { let r_ : Ptr< std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = (r_ ).clone() ;
} , | __return: Ptr< CxxVector<i64> > , | { { temporary!(__tmp_24: Value<std_ranges___detail__To_std_vector_long__std_allocator_long___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges___detail__To_std_vector_long__std_allocator_long___ :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( LvalueRef::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(<std_ranges___detail__To_std_vector_long__std_allocator_long___ >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) } ;
return ;
;
} ) )) ;
;
;
  { apply_27 ( __return.clone() , LvalueRef ::bind ( forwarder_ .as_pointer() ) , RvalueRef ::bind ( field_ptr!(self__ , _M_args) ) , ) }   ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            temporary!(__tmp_25: Value<std_ranges_views__Chunk > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_ranges_views__Chunk::operator_call_1_class_std_ranges_iota_view_int__int__long(
                    LvalueRef::bind(temporary!(
                        __tmp_25 = Rc::new(RefCell::new(<std_ranges_views__Chunk>::default()))
                    )),
                    RvalueRef::bind((r_).clone()),
                    field!(this, _M_arg).read() as i64,
                )
            }
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<Generic> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_26: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__Transform :: operator_call_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____const_class__lambda_at_ranges_piped_to_containers_cpp_20_32__ref ( LvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set___ >::default() );
        field!(this, _M_args).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set___ , #[offset(0)] #[byte_size(1)] pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_set____class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__(
        __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
        self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__>,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    ) {
        let self__ = self__.as_pointer();
        let r_ = r_.as_pointer();
        let forwarder_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {
                let r_ : Ptr< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > = (r_ ).clone() ;
            },
            |__return: Ptr<std_set_int__std_less_int___std_allocator_int__>| {
                {
                    temporary!(__tmp_27: Value<std_ranges___detail__To2_std_set_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_ranges___detail__To2_std_set_ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__ ( LvalueRef::bind(temporary!(__tmp_27 = Rc::new(RefCell::new(<std_ranges___detail__To2_std_set_ >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , )
                };
                return;
            }
        )));
        {
            apply_28(
                __return.clone(),
                LvalueRef::bind(forwarder_.as_pointer()),
                RvalueRef::bind(field_ptr!(self__, _M_args)),
            )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i8>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__char__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__char__ , #[offset(0)] pub _M_arg : i8 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
        r_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_28: Value<std_ranges_views__Split > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_views__Split::operator_call_1_class_std_basic_string_char__ref_const_char_ref(
                LvalueRef::bind(temporary!(
                    __tmp_28 = Rc::new(RefCell::new(<std_ranges_views__Split>::default()))
                )),
                __return.clone(),
                LvalueRef::bind((r_).clone()),
                LvalueRef::bind(field_ptr!(this, _M_arg)),
            )
        };
        return;
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<Generic> >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<Generic> , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___ ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ > , r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_29: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Transform :: operator_call_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____const_class__lambda_at_ranges_piped_to_containers_cpp_32_60__ref ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , ) { field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ >::default() ); field!(this, _M_args).write(<std_tuple__ >::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______ , #[offset(0)] #[byte_size(1)] pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ { pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_class_std_basic_string_char________class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( __return: Ptr< CxxVector<Vec<i8>> > , self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >, r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let self__ = self__.as_pointer(); let r_ = r_.as_pointer(); let forwarder_ : Value<FnPtr<Generic> > = Rc::new(RefCell::new(lambda! ( Generic , { let r_ : Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ > = (r_ ).clone() ;
} , | __return: Ptr< CxxVector<Vec<i8>> > , | { { temporary!(__tmp_30: Value<std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( LvalueRef::bind(temporary!(__tmp_30 = Rc::new(RefCell::new(<std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) } ;
return ;
;
} ) )) ;
;
;
  { apply_29 ( __return.clone() , LvalueRef ::bind ( forwarder_ .as_pointer() ) , RvalueRef ::bind ( field_ptr!(self__ , _M_args) ) , ) }   ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> bool > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ > , r_: LvalueRef<CxxVector<i32> >, ) { let this = this.const_cast(); let r_ = r_.as_pointer(); { temporary!(__tmp_31: Value<std_ranges_views__Filter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges_views__Filter :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ref ( LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(<std_ranges_views__Filter >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = arg_.as_pointer();
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ >::default() );
        field!(this, _M_arg).write(arg_.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__ , #[offset(0)] pub _M_arg : i32 , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            temporary!(__tmp_32: Value<std_ranges_views__Take > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_views__Take :: operator_call_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref_long ( LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(<std_ranges_views__Take >::default() )))) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) ,   field!(this , _M_arg).read() as i64   , )
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long_____
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Split__char__
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_______
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Take__int__
{}
pub fn operator_bitor_71(
    __return: Ptr<CxxVector<i32>>,
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_vector____class_std_ranges_iota_view_int__int_ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_72(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) -> std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    return {
        std_ranges_views__Reverse::operator_call_1_class_std_vector_int__ref(
            LvalueRef::bind((self__).clone()),
            LvalueRef::bind((r_).clone()),
        )
    };
}
pub fn operator_bitor_73(
    __return: Ptr<CxxVector<i64>>,
    r_: RvalueRef<
        std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_long______class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_74(
    r_: RvalueRef<std_ranges_iota_view_int__int_>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_>,
) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ :: operator_call_2_class_std_ranges_iota_view_int__int_ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
    };
}pub fn operator_bitor_75 ( r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ >, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___ ( LvalueRef::bind((self__ ).clone()) , RvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_76(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To2_std_set____class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_77(
    __return: Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
    r_: LvalueRef<Vec<i8>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_78(
    __return: Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
    r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_79(
    __return: Ptr<CxxVector<Vec<i8>>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_class_std_basic_string_char________class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_80(
    __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_81(
    __return: Ptr< std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    self__: LvalueRef<Const<std_ranges_views__Reverse>>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.const_cast();
    std_ranges_views__Reverse :: operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__ ( LvalueRef::bind((self__ ).clone()) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
pub fn operator_bitor_82(
    __return: Ptr< std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >,
    r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_>,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind((self__ ).clone()) , __return.clone() , LvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ {
    pub fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_39_25_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_20_32_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }    pub fn operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_32_60_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<Generic> >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ {
    pub fn operator_call_1_char(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i8>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    pub fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_::constructor_1_1(
                __v.as_pointer(),
                0,
                RvalueRef::bind((args_).clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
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
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<CxxVector<i32>>,
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(begin_39.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(end_40.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
}
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<Vec<i8>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char____ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< Vec<i8> > , }
impl std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(begin_39.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i8>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_basic_string_char__ref(
            LvalueRef::bind(end_40.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
}
thread_local!(
    pub static _S_has_simple_call_op_83: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__All {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_,
}
impl std_ranges_views__All {
    pub fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_iota_view_int__int_() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___() -> bool
    {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn _S_noexcept_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(
                        __v.as_pointer(),
                        LvalueRef::bind((r_).clone()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) -> std_ranges_iota_view_int__int_ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return *r_.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator_ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return *r_.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int___(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            return *r_.upgrade().deref();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Vec<i8>>,
    ) -> std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___
    {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char___(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
        r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(__return.clone(), RvalueRef::bind((r_ ).clone() )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(__return.clone(), RvalueRef::bind((r_ ).clone() )) ;
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            __return.write((*r_.upgrade().deref()).clone());
            return;
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static all_84: Value<std_ranges_views__All> =
        Rc::new(RefCell::new(<std_ranges_views__All>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() );   { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} pub fn operator_assign_6 ( this: LvalueRef<Self> , val_ : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let val_ : Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(val_)) ;
  { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std___cpp2rust_optional_payload_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_construct_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char_____ ( LvalueRef::bind(field_ptr!(field_ptr!(this , __base) , _M_payload) ) , RvalueRef ::bind ( val_ .as_pointer() ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn to_bool ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_is_engaged ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} pub fn operator_deref_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > { let this = this.as_pointer(); return LvalueRef ::bind ( (  { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_get ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ).as_pointer() ) ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ { __base : <std__Optional_base_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(16)]
pub struct std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { #[offset(0)] #[byte_size(16)] pub __base : std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(<std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() ); } pub  fn constructor_3(this: Ptr<Self>, other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >, ) { let other_ = other_.as_pointer(); field!(this, __base).write(<std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() );   { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
} }
impl CopyAssignable for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn copy_assign ( this: LvalueRef<Self> , other_: LvalueRef<Const<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >>, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this = this.as_pointer(); let other_ = other_.const_cast(); if   ((other_ ).clone()) != this   {   { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >, ) -> LvalueRef<std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ > { let this = this.as_pointer(); let other_ = other_.as_pointer();   { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ;
  { std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::_M_reset ( LvalueRef::bind(field_ptr!(other_ , __base) ) , ) }   ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { fn default() -> Self { { std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { __base : <std__Optional_base_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    #[offset(0)]
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >,
    ) {
        let other_ = other_.as_pointer();
        field!(this, _M_offset).write(-1_i32 as i64);
        assign!(*this = RvalueRef(other_));
    }
    pub fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, _M_offset).read() >= 0_i64;
    }
    pub fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __n: Value<isize> =
                    Rc::new(RefCell::new(field!(this, _M_offset).read() as isize));
                Addition::addition( __return.clone() , (temporary!(__tmp_33, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_33.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) )).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())
            }
        };
        return;
    }
    pub fn _M_set(
        this: LvalueRef<Self>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
        it_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) {
        let this = this.as_pointer();
        let r_ = r_.as_pointer();
        let it_ = it_.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            let __rhs =   ( match (temporary!(__tmp_35, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_35.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) ),) { (tmp_34_,) => { {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), ((it_ ).clone()).bind_lvalue_const(), ((tmp_34_ ).clone()).bind_lvalue_const()); __r.as_pointer().read()} } } ) as i64   ;
            field!(this, _M_offset).write(__rhs)
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this = this.as_pointer(); let other_ = other_.as_pointer(); field!(this , _M_offset) .write( field!(other_, _M_offset).read() ) ;
field!(other_, _M_offset) .write(   - 1_i32 as i64   ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { #[offset(0)] #[byte_size(16)] pub __base : std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub  fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >>, ) { let _a0 = _a0.const_cast(); std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_2(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) { let _a0 = _a0.as_pointer(); std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_3(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { fn default() -> Self { { std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { __base : <std_ranges___detail___non_propagating_cache_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____
{}
impl std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn _S_iter_cat ( ) -> BidirectionalIteratorTag { ;
;
{ return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
pub fn operator_eq_3(
    x_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator >>,
    y_: LvalueRef<Const<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { #[offset(0)] #[byte_size(1)] pub __base : std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ > , }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges___detail___filter_view_iter_cat_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); Constructor::construct( field_ptr!(this, _M_current) , (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<i32 > { let this = this.const_cast(); return LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) ;
} pub fn operator_dec_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > { let this = this.as_pointer(); let mut __do_while = true ;
'loop_: while __do_while || ( ! (   { __invoke_20 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_pred) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) }   ) ) { __do_while = false ;
PrefixDecrement::prefix_decrement((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = RandomAccessIterator<i32> ; type Reference = LvalueRef<i32 >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_pred : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ , #[offset(8)] #[byte_size(8)] _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , pred_: FnPtr<fn(i32 ,) -> bool > , ) { let pred_ : Value<FnPtr<fn(i32 ,) -> bool > >  = Rc::new(RefCell::new(pred_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_3(field_ptr!(this, _M_pred), RvalueRef::bind(pred_ .as_pointer() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this = this.as_pointer(); if   { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   { { temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_36,   { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , __tmp_36.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } object!(it_,  RandomAccessIterator<i32>  , |it_| { temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = find_if_57.with(|v| v.as_pointer()) ; temporary!(__tmp_37, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_37.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); temporary!(__tmp_38, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_38.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges___find_if_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class_std_reference_wrapper_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ ( LvalueRef::bind(__object) , it_.clone() , ParameterObject::bind(__tmp_37.as_pointer()) , ParameterObject::bind(__tmp_38.as_pointer()) ,   { ref_85 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_39_25__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(this , _M_pred) ) , ) }   ).as_pointer() ) , ) }   , <std_identity >::default() , ) }    }); ;
;
  { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , LvalueRef ::bind ( it_ .as_pointer() ) , ) }   ;
{ temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_39, Constructor::construct( __tmp_39.as_pointer() , ((it_ .as_pointer() ).bind_rvalue(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_40, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_40.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pred).write({ (*_a0.upgrade().deref()) . _M_pred .clone() } ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
thread_local!(
    pub static _S_arity_86: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_87: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Filter {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_,
}
impl std_ranges_views__Filter {
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_piped_to_containers_cpp_39_25__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
        r_: LvalueRef<CxxVector<i32>>,
        p_: LvalueRef<Const<FnPtr<fn(i32) -> bool>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let p_ = p_.const_cast();
        std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_2(__return.clone(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*p_.upgrade().deref()) .copy_from()  }) ;
        return;
    }
}
thread_local!(
    pub static filter_88: Value<std_ranges_views__Filter> =
        Rc::new(RefCell::new(<std_ranges_views__Filter>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(24)]
    _M_end: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_false_ { _M_end : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(24)]
    _M_end: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_,
}
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Sentinel_true_ { _M_end : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , } } } }
pub fn operator_eq_89(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_90(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_cmp_91(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_92(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_93(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >>,
) -> i32 {
    let i_ = i_.const_cast();
    {
        return {
            std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ , #[offset(0)] #[byte_size(24)] _M_current : std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , #[offset(24)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > , mut current_: std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ >::default() ); field!(this, _M_current).write(current_ ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_41: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<Generic> >  = (  { std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ; temporary!(__tmp_41 = Rc::new(RefCell::new(  { std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_11 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_41.as_pointer() ) , ) }   } ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ > { let this = this.as_pointer(); std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { __base : <std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_false_ >::default() , _M_current : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__>::null() , } } } }
pub fn operator_cmp_94(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_92(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ , #[offset(0)] #[byte_size(24)] _M_current : std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ , #[offset(24)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = this.const_cast(); return { temporary!(__tmp_42: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<Generic> >  = (  { std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).const_cast() ; temporary!(__tmp_42 = Rc::new(RefCell::new(  { std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_21 ( LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , ) }   } ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
impl Default for std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { fn default() -> Self { { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_true_ { __base : <std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32_____iter_cat_true_ >::default() , _M_current : <std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ >::default() , _M_parent : Ptr::<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___ , #[offset(0)] #[byte_size(16)] pub _M_base : std_ranges_chunk_view_std_ranges_iota_view_int__int__ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__ , }
impl std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_chunk_view_std_ranges_iota_view_int__int__ , fun_: FnPtr<Generic> , ) { let fun_ : Value<FnPtr<Generic> >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___ >::default() ); field!(this, _M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_true_
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Sentinel_false_ { #[offset(0)] #[byte_size(40)] _M_end : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_1(field_ptr!(this, _M_end)) ;
} }
pub fn operator_eq_95(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_96(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_97(
    __return: Ptr<Vec<i8>>,
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
) {
    let i_ = i_.const_cast();
    {
        std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , __return.clone() , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ , #[offset(0)] #[byte_size(40)] _M_current : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , #[offset(40)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ > , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { fn _S_iter_concept ( ) -> ForwardIteratorTag { { { { return ForwardIteratorTag ;
} } } panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ >::default() ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_1(field_ptr!(this, _M_current)) ;
field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ > , mut current_: std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator , ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60_____iter_cat_false_ >::default() ); field!(this, _M_current).write((current_ ).clone() ); field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , __return: Ptr< Vec<i8> > , ) { let this = this.const_cast(); { temporary!(__tmp_43: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let _f: Ptr< FnPtr<Generic> >  = (  { std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ; temporary!(__tmp_43 = Rc::new(RefCell::new(  { std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_deref ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) }   ))); __invoke_15 ( __return.clone() , LvalueRef ::bind ( _f ) , RvalueRef ::bind ( __tmp_43.as_pointer() ) , ) }   } ;
return ;
;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ > { let this = this.as_pointer(); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind(field_ptr!(this , _M_current) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this = this.as_pointer(); let mut tmp_ : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = () ; type Reference = Vec<i8> ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60___ , #[offset(0)] #[byte_size(32)] pub _M_base : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__ , }
impl std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ { pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, fun_: FnPtr<Generic> , ) { let base_ = base_.as_pointer(); let fun_ : Value<FnPtr<Generic> >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60___ >::default() ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
std_ranges___detail___box__lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { let this = this.as_pointer(); return { let __v: Value<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_5(field_ptr!(this, _M_base), LvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_fun).write(field!(_a0, _M_fun).cloned() ); } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_fun).write({ (*_a0.upgrade().deref()) . _M_fun .clone() } ); } }
thread_local!(
    pub static _S_arity_98: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_99: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Transform {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_,
}
impl std_ranges_views__Transform {
    pub fn operator_call_1_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int____const_class__lambda_at_ranges_piped_to_containers_cpp_20_32__ref ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int__ >, f_: LvalueRef<Const<FnPtr<Generic> >>, ) -> std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__::constructor_2(__v.as_pointer(), {  *r_.upgrade().deref()   }, { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_call_1_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char____const_class__lambda_at_ranges_piped_to_containers_cpp_32_60__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
        r_: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
        f_: LvalueRef<Const<FnPtr<Generic>>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        {
            temporary!(__tmp_44: Value<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_44, std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_6(__tmp_44.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) , { (*f_.upgrade().deref()) .copy_from()  })
        };
        return;
    }
}
thread_local!(
    pub static transform_100: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
pub fn operator_eq_101(
    y_: LvalueRef<Const<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ >>,
    x_: LvalueRef<Const<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ >>,
) -> bool {
    let y_ = y_.const_cast();
    let x_ = x_.const_cast();
    return (({
        std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::count ( LvalueRef::bind((y_ ).clone()) , )
    }) == 0_i64)
        || ({
            operator_eq_2 ( LvalueRef ::bind ( (  { std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::base_5 ( LvalueRef::bind((y_ ).clone()) , ) }   ).const_cast() ) , LvalueRef ::bind ( field_ptr!(x_ , _M_end) ) , )
        });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { #[offset(0)] #[byte_size(16)] _M_end : std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_::constructor_1(field_ptr!(this, _M_end)) ;
} pub  fn constructor_2(this: Ptr<Self>, mut end_: std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ , ) { field!(this, _M_end).write((end_ ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____ , #[offset(0)] #[byte_size(16)] pub _M_base : std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ , #[offset(16)] _M_count : i64 , }
impl std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ { pub  fn constructor_2(this: Ptr<Self>, base_: ParameterObject<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, mut count_: i64 , ) { let base_ = base_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____ >::default() ); std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind((base_ ).clone() )) ;
field!(this, _M_count).write(count_ ); } pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ { let this = this.as_pointer(); { return { let __v: Value<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__::constructor_2(__v.as_pointer(),   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , field!(this , _M_count).read() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub fn end_7 ( this: LvalueRef<Self> , ) -> std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ { let this = this.as_pointer(); { return { let __v: Value<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_::constructor_2(__v.as_pointer(),   { std_ranges___access__End :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_count).write({ (*_a0.upgrade().deref()) . _M_count  } ); } }
thread_local!(
    pub static __is_empty_view_102: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_empty_view_103: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_basic_string_view_104: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_basic_string_view_105: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_iota_view_106: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_iota_view_107: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_repeat_view_108: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_arity_109: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_110: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Take {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl std_ranges_views__Take {
    pub fn operator_call_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__long ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >, mut n_ : i64 , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                n_ = libcc2rs::min(
                    {
                        std_ranges___distance_fn :: operator_call_3_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(distance_48.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                    },
                    n_,
                );
                let mut begin_: std_ranges_iota_view_int__int___Iterator = {
                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                };
                let mut end_: std_ranges_iota_view_int__int___Iterator =
                    { operator_add_62(begin_, n_ as isize) };
                {
                    {
                        {
                            return {
                                let __v: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), begin_ , end_ ) ;
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25_____ref_long(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >,
        r_: LvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
        mut n_: i64,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    {
                        temporary!(__tmp_45: Value<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(( *r_.upgrade().deref()  ).clone() )))) , n_ )
                    };
                    return;
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static take_111: Value<std_ranges_views__Take> =
        Rc::new(RefCell::new(<std_ranges_views__Take>::default()));
);
thread_local!(
    pub static _S_arity_112: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_113: Value<bool> =
        Rc::new(RefCell::new((true) || ((false) && (true))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__LazySplit {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__LazySplit_,
}
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { pub  fn constructor_3_1(this: Ptr<Self>, r_: LvalueRef<Vec<i8> >, e_: i8 , ) { let r_ = r_.as_pointer(); let e_ : Value<i8 >  = Rc::new(RefCell::new(e_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char___ >::default() ); field!(this, _M_base).write(  { std_ranges_views__All :: operator_call_2_class_std_basic_string_char__ref ( LvalueRef::bind(all_84.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ); field!(this, _M_pattern).write(  { std_ranges_views__Single :: operator_call_1_char ( LvalueRef::bind(single_63.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( e_ .as_pointer() ) , ) }   ); field!(this, _M_cached_begin).write(<std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ >::default() ); } }
pub fn operator_eq_96(
    x_: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator >>,
    y_: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return (Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_cur)).bind_lvalue_const(),
        (field_ptr!(y_, _M_cur)).bind_lvalue_const(),
    )) && ({ field!(x_, _M_trailing_empty).read() as i32 } == {
        field!(y_, _M_trailing_empty).read() as i32
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { #[offset(0)] #[byte_size(8)] _M_parent : Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ > , #[offset(8)] #[byte_size(8)] _M_cur : RandomAccessIterator<i8> , #[offset(16)] #[byte_size(16)] _M_next : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , #[offset(32)] _M_trailing_empty : bool , }
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_parent).write(Ptr::<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__>::null() ); field!(this, _M_cur).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(field_ptr!(this, _M_next)) ;
field!(this, _M_trailing_empty).write(false ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ > , current_: ParameterObject<RandomAccessIterator<i8> >, mut next_: std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , ) { let current_ = current_.as_pointer(); field!(this, _M_parent).write((parent_ ).clone() ); Constructor::construct( field_ptr!(this, _M_cur) , (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_next).write((next_ ).clone() ); field!(this, _M_trailing_empty).write(false ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let this = this.const_cast(); { temporary!(__tmp_46: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_46, Constructor::construct( __tmp_46.as_pointer() , ((field_ptr!(this , _M_cur) ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_47,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , __tmp_47.as_pointer() , ) }   )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator > { let this = this.as_pointer(); { temporary!(__tmp_48: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_cur) ).bind_lvalue(), (temporary!(__tmp_48,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(field_ptr!(this , _M_next) ) , __tmp_48.as_pointer() , ) }   )).bind_rvalue()).as_pointer() } ;
if { temporary!(__tmp_49: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));NotEqualComparable::is_not_equal((field_ptr!(this , _M_cur) ).bind_lvalue_const(), (temporary!(__tmp_49, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_49.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) )).bind_lvalue_const()) } { { temporary!(__tmp_50: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));MoveAssignable::move_assign((field_ptr!(this , _M_cur) ).bind_lvalue(), (temporary!(__tmp_50,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(field_ptr!(this , _M_next) ) , __tmp_50.as_pointer() , ) }   )).bind_rvalue()).as_pointer() } ;
if { temporary!(__tmp_51: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Cpp17EqualityComparable::is_equal((field_ptr!(this , _M_cur) ).bind_lvalue_const(), (temporary!(__tmp_51, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_51.as_pointer() , LvalueRef ::bind ( field_ptr!(field!(this , _M_parent).cloned() , _M_base) ) , ) )).bind_lvalue_const()) } { field!(this , _M_trailing_empty) .write( true ) ;
{ temporary!(__tmp_52: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs = { let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_52, Constructor::construct( __tmp_52.as_pointer() , ((field_ptr!(this , _M_cur) ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_53, Constructor::construct( __tmp_53.as_pointer() , ((field_ptr!(this , _M_cur) ).bind_lvalue_const(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
field!(this , _M_next) .write( __rhs ) } ;
} else { { temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));let __rhs =   { temporary!(__tmp_54, Constructor::construct( __tmp_54.as_pointer() , ((field_ptr!(this , _M_cur) ).bind_lvalue_const(),)) ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::_M_find_next ( LvalueRef::bind(field!(this , _M_parent).cloned() ) , ParameterObject::bind(__tmp_54.as_pointer()) , ) }   ;
field!(this , _M_next) .write( __rhs ) } ;
} } else { field!(this , _M_trailing_empty) .write( false ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this = this.as_pointer(); let mut tmp_ : std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator = (  * this .upgrade().deref()   ).clone() ;
;
;
std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator :: operator_inc_5 ( LvalueRef::bind((this ).clone()) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type DifferenceType = i64 ; type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Sentinel
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i8>,
}
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Sentinel { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char___ , #[offset(8)] #[byte_size(1)] _M_pattern : std_ranges_single_view_char_ , #[offset(16)] #[byte_size(16)] _M_cached_begin : std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ , }
impl std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ { pub fn begin ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this = this.as_pointer(); if ! (   { std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::to_bool ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   ) { { temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ :: operator_assign_6 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) ,   { let __object = this.clone(); temporary!(__tmp_55, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_55.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) ); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::_M_find_next ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_55.as_pointer()) , ) }   , ) } ;
} { temporary!(__tmp_56: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_56, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_56.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , { ( *(  { std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__ :: operator_deref_8 ( LvalueRef::bind(field_ptr!(this , _M_cached_begin) ) , ) }   ).as_pointer().upgrade().deref()  ).clone()  }) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end ( this: LvalueRef<Self> , ) -> std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { let this = this.as_pointer(); { { temporary!(__tmp_57: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_57, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_57.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) , { let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_1(__v.as_pointer()) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} panic!("ub: non-void function does not return a value") } pub fn _M_find_next ( this: LvalueRef<Self> , it_ : ParameterObject<RandomAccessIterator<i8> > , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let it_ = it_.as_pointer(); let this = this.as_pointer(); let __decomp_115 : Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new({ temporary!(__tmp_59: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_60: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_58: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = search_58.with(|v| v.as_pointer()) ; temporary!(__tmp_58, std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_58.as_pointer(), ParameterObject::bind(temporary!(__tmp_59, Constructor::construct( __tmp_59.as_pointer() , (((it_ ).clone()).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_60, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_60.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ); std_ranges___search_fn :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_char_ptr__class_std_basic_string_char______class_std_ranges_single_view_char__ref_struct_std_ranges_equal_to_struct_std_identity_struct_std_identity ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_58.as_pointer() ) , LvalueRef ::bind ( field_ptr!(this , _M_pattern) ) , <std_ranges_equal_to >::default() , <std_identity >::default() , <std_identity >::default() , ) }   } )) ;
;
object!(__b,  RandomAccessIterator<i8>  , |__b| ( { get_54 ( __b.clone() , RvalueRef ::bind ( __decomp_115 .as_pointer() ) , ) } ) ); ;
object!(__e,  RandomAccessIterator<i8>  , |__e| ( { get_55 ( __e.clone() , RvalueRef ::bind ( __decomp_115 .as_pointer() ) , ) } ) ); ;
;
if { temporary!(__tmp_61: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( NotEqualComparable::is_not_equal((__b .as_pointer() ).bind_lvalue_const(), (temporary!(__tmp_61, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_basic_string_char____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_61.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )).bind_lvalue_const()) ) && (   { std_ranges___access__Empty :: operator_call_2_class_std_ranges_single_view_char__ref ( LvalueRef::bind(empty_42.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_pattern) ) , ) }   ) } { PrefixIncrement::prefix_increment((__b .as_pointer() ).bind_lvalue()).as_pointer() ;
PrefixIncrement::prefix_increment((__e .as_pointer() ).bind_lvalue()).as_pointer() ;
} { temporary!(__tmp_62: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_63: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::constructor_2_1(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_62, Constructor::construct( __tmp_62.as_pointer() , ((__b .as_pointer() ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_63, Constructor::construct( __tmp_63.as_pointer() , ((__e .as_pointer() ).bind_lvalue_const(),)) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).read() ); field!(this, _M_base).write(field!(_a0, _M_base).cloned() ); field!(this, _M_pattern).write(field!(_a0, _M_pattern).read() ); std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_2(field_ptr!(this, _M_cached_begin), LvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, _M_base).write({ (*_a0.upgrade().deref()) . _M_base .clone() } ); field!(this, _M_pattern).write({ (*_a0.upgrade().deref()) . _M_pattern  } ); std_ranges___detail___non_propagating_cache_std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized__::constructor_3(field_ptr!(this, _M_cached_begin), RvalueRef::bind(field_ptr!(_a0 , _M_cached_begin) )) ;
} }
thread_local!(
    pub static _S_arity_116: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_117: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Split {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_,
}
impl std_ranges_views__Split {
    pub fn operator_call_1_class_std_basic_string_char__ref_const_char_ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ >,
        r_: LvalueRef<Vec<i8>>,
        f_: LvalueRef<Const<i8>>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__::constructor_3_1(__return.clone(), LvalueRef::bind((r_ ).clone() ),  f_.read()  ) ;
        return;
    }
}
thread_local!(
    pub static split_118: Value<std_ranges_views__Split> =
        Rc::new(RefCell::new(<std_ranges_views__Split>::default()));
);
thread_local!(
    static _S_needs_cached_begin_119: Value<bool> =
        Rc::new(RefCell::new((!(true)) && (!((true) && (true)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ , }
impl std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut r_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        field!(this, _M_base).write((r_).clone());
        field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ >::default() );
    }    pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_pointer();
        {
            temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                temporary!(__tmp_64, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , __tmp_64.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) );
                make_reverse_iterator_5(ParameterObject::bind(__tmp_64.as_pointer()))
            };
        };
    }    pub fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____{
        let this = this.as_pointer();
        {
            temporary!(__tmp_65: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            return {
                temporary!(__tmp_65, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , __tmp_65.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) );
                make_reverse_iterator_5(ParameterObject::bind(__tmp_65.as_pointer()))
            };
        };
    }
}
thread_local!(
    static _S_needs_cached_begin_120: Value<bool> =
        Rc::new(RefCell::new((!(true)) && (!((false) && (false)))));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ , #[offset(0)] #[byte_size(16)] pub _M_base : std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ , #[offset(0)] #[byte_size(1)] _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_ , }
impl std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ { pub  fn constructor_2(this: Ptr<Self>, r_: ParameterObject<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >, ) { let r_ = r_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ >::default() ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind((r_ ).clone() )) ;
field!(this, _M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25_____0_ >::default() ); } pub fn begin_6 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { let this = this.as_pointer(); return   { make_reverse_iterator_6 (   { std_ranges___access__End :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , ) }   ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator_ { let this = this.as_pointer(); return   { make_reverse_iterator_6 (   { std_ranges___access__Begin :: operator_call_2_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25___ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , ) }   ;
} pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(field_ptr!(this, _M_base), RvalueRef::bind(field_ptr!(_a0 , _M_base) )) ;
field!(this, _M_cached_begin).write({ (*_a0.upgrade().deref()) . _M_cached_begin  } ); } }
thread_local!(
    pub static __is_reversible_subrange_121: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_reversible_subrange_122: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_reverse_view_123: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static __is_reverse_view_124: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static _S_has_simple_call_op_125: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Reverse {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Reverse_,
}
impl std_ranges_views__Reverse {
    pub fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                return {
                    let __v: Value<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class_std_ranges_filter_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_piped_to_containers_cpp_39_25__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr< std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___ >,
        r_: RvalueRef<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            {
                {
                    temporary!(__tmp_66: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___::constructor_2(__return.clone(), ParameterObject::bind(temporary!(__tmp_66, std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__::constructor_5(__tmp_66.as_pointer(), RvalueRef::bind((r_ ).clone() )) )) )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static reverse_126: Value<std_ranges_views__Reverse> =
        Rc::new(RefCell::new(<std_ranges_views__Reverse>::default()));
);
pub fn operator_eq_90(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_eq_59(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn operator_cmp_92(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_61(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    #[offset(0)]
    #[byte_size(4)]
    _M_current: std_ranges_iota_view_int__int___Iterator,
    #[offset(4)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
    #[offset(8)]
    _M_n: i64,
    #[offset(16)]
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
    fn constructor_1(
        this: Ptr<Self>,
        mut parent_: Ptr<std_ranges_chunk_view_std_ranges_iota_view_int__int__>,
        mut current_: std_ranges_iota_view_int__int___Iterator,
        mut missing_: i64,
    ) {
        field!(this, _M_current).write(current_);
        field!(this, _M_end).write(  { std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(parent_ , _M_base) ) , ) }   );
        field!(this, _M_n).write(field!(parent_, _M_n).read());
        field!(this, _M_missing).write(missing_);
    }
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }    pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_{
        let this = this.const_cast();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return {
            temporary!(__tmp_67: Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = take_111.with(|v| v.as_pointer());
                temporary!(__tmp_67, std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::constructor_2_1(__tmp_67.as_pointer(), field!(this , _M_current).read() , field!(this , _M_end).read() ) );
                std_ranges_views__Take :: operator_call_1_class_std_ranges_subrange_struct_std_ranges_iota_view_int__int___Iterator__long ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_67.as_pointer() ) , field!(this , _M_n).read() , )
            }
        };
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_> {
        let this = this.as_pointer();
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        let __rhs = {
            std_ranges___advance_fn :: operator_call_3_struct_std_ranges_iota_view_int__int___Iterator_struct_std_ranges_iota_view_int__int___Iterator ( LvalueRef::bind(advance_47.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_current) ) , field!(this , _M_n).read() , field!(this , _M_end).read() , )
        };
        field!(this, _M_missing).write(__rhs);
        return LvalueRef::bind((this).clone());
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
        {
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
                _M_current: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_end: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_n: 0_i64,
                _M_missing: 0_i64,
            }
        }
    }
}
pub fn operator_cmp_127(
    x_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_>>,
    y_: LvalueRef<Const<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_>>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        operator_cmp_61(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    #[offset(0)]
    #[byte_size(4)]
    _M_current: std_ranges_iota_view_int__int___Iterator,
    #[offset(4)]
    #[byte_size(4)]
    _M_end: std_ranges_iota_view_int__int___Iterator,
    #[offset(8)]
    _M_n: i64,
    #[offset(16)]
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
    fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn constructor_2(this: Ptr<Self>) {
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
        {
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_false_ {
                _M_current: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_end: <std_ranges_iota_view_int__int___Iterator>::default(),
                _M_n: 0_i64,
                _M_missing: 0_i64,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_chunk_view_std_ranges_iota_view_int__int___,
    #[offset(0)]
    #[byte_size(8)]
    _M_base: std_ranges_iota_view_int__int_,
    #[offset(8)]
    _M_n: i64,
}
impl std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
    pub fn constructor_1(this: Ptr<Self>, mut base_: std_ranges_iota_view_int__int_, mut n_: i64) {
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_chunk_view_std_ranges_iota_view_int__int___ >::default() );
        field!(this, _M_base).write(base_);
        field!(this, _M_n).write(n_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub fn begin_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_::constructor_1(
                __v.as_pointer(),
                (this).clone(),
                {
                    std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                },
                0_i64,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_ {
        let this = this.const_cast();
        {
            let mut missing_: i64 = (field!(this, _M_n).read()
                - (({
                    std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(distance_48.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , )
                }) % field!(this, _M_n).read()))
                % field!(this, _M_n).read();
            return {
                let __v: Value<
                    std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ranges_chunk_view_std_ranges_iota_view_int__int____Iterator_true_::constructor_1(__v.as_pointer(), (this ).clone() ,   { std_ranges___access__End :: operator_call_2_const_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) }   , missing_ ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static _S_arity_128: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_129: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Chunk {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_,
}
impl std_ranges_views__Chunk {
    pub fn operator_call_1_class_std_ranges_iota_view_int__int__long(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
        mut n_: i64,
    ) -> std_ranges_chunk_view_std_ranges_iota_view_int__int__ {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        return {
            let __v: Value<std_ranges_chunk_view_std_ranges_iota_view_int__int__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_chunk_view_std_ranges_iota_view_int__int__::constructor_1(
                __v.as_pointer(),
                { *r_.upgrade().deref() },
                n_,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static chunk_130: Value<std_ranges_views__Chunk> =
        Rc::new(RefCell::new(<std_ranges_views__Chunk>::default()));
);
thread_local!(
    pub static __toable_131: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __toable_132: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __toable_133: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static __toable_134: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn to_135(__return: Ptr<CxxVector<i32>>, r_: RvalueRef<std_ranges_iota_view_int__int_>) {
    let r_ = r_.as_pointer();
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_68: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_68 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            vector_construct_values_136(
                                __return.clone(),
                                {
                                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                {
                                    std_ranges___access__End :: operator_call_2_class_std_ranges_iota_view_int__int__ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                LvalueRef::bind(__tmp_68.as_pointer()),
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
pub fn to_137(
    __return: Ptr<CxxVector<i64>>,
    r_: RvalueRef<
        std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    >,
) {
    let r_ = r_.as_pointer();
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    CxxVector::construct_range( __return.clone() , ((Rc::new(RefCell::new(  { std_ranges___access__Begin :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(  { std_ranges___access__End :: operator_call_2_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int______ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , ) }   ))).as_pointer()).bind_parameter_object(), ()) ;
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn to_138(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
) {
    let r_ = r_.as_pointer();
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    std_set_int__std_less_int___std_allocator_int__::constructor_8_1(
                        __return.clone(),
                        {
                            std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                        },
                        {
                            std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32___ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                        },
                    );
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn to_139(
    __return: Ptr<CxxVector<Vec<i8>>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >,
) {
    let r_ = r_.as_pointer();
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_69: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_69 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            vector_construct_values_140(
                                __return.clone(),
                                {
                                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( LvalueRef::bind(begin_39.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                {
                                    std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60___ref ( LvalueRef::bind(end_40.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                LvalueRef::bind(__tmp_69.as_pointer()),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__InputIter_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___
{}
impl IteratorTraits for std_ranges___detail__InputIter_std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32___ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = Ptr< i32 > ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub fn to_141(__return: Ptr<CxxVector<i32>>, r_: RvalueRef<std_ranges_iota_view_int__int_>) {
    let r_ = r_.as_pointer();
    {
        {
            {
                {
                    to_135(__return.clone(), RvalueRef::bind((r_).clone()))
                };
                return;
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn to_142(
    __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
) {
    let r_ = r_.as_pointer();
    {
        {
            {
                {
                    to_138(__return.clone(), RvalueRef::bind((r_).clone()))
                };
                return;
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__To_std_vector_long__std_allocator_long___ {}
impl std_ranges___detail__To_std_vector_long__std_allocator_long___ {
    pub fn operator_call_1_class_std_ranges_reverse_view_class_std_ranges_ref_view_class_std_vector_int_____(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<CxxVector<i64>>,
        r_: RvalueRef<
            std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            to_137(__return.clone(), RvalueRef::bind((r_).clone()))
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____
{}
impl std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_split_view_class_std_ranges_ref_view_class_std_basic_string_char_____class_std_ranges_single_view_char_____class__lambda_at_ranges_piped_to_containers_cpp_32_60__ ( this: LvalueRef<Const<Self>> , __return: Ptr< CxxVector<Vec<i8>> > , r_: RvalueRef<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ >, ) { let this = this.const_cast(); let r_ = r_.as_pointer();   { to_139 ( __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , ) }   ;
return ;
;
} }pub fn to_143 ( ) -> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____{
    return {
        let __v: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____::constructor_1_1(__v.as_pointer(), 0 ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}pub fn to_144 ( ) -> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______{
    return {
        let __v: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______::constructor_1_1(__v.as_pointer(), 0 ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__To2_std_vector_ {}
impl std_ranges___detail__To2_std_vector_ {
    pub fn operator_call_1_class_std_ranges_iota_view_int__int_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<CxxVector<i32>>,
        r_: RvalueRef<std_ranges_iota_view_int__int_>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            to_141(__return.clone(), RvalueRef::bind((r_).clone()))
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__To2_std_set_ {}
impl std_ranges___detail__To2_std_set_ {
    pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_set_int__std_less_int___std_allocator_int__>,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            to_142(__return.clone(), RvalueRef::bind((r_).clone()))
        };
        return;
    }
}
pub fn to_145() -> std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ {
    return {
        let __v: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__::constructor_1_1(
            __v.as_pointer(),
            0,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn to_146() -> std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ {
    return {
        let __v: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__::constructor_1_1(
            __v.as_pointer(),
            0,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_set_int_ {}
impl std___cpp2rust_key_of_set_int_ {
    pub fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.const_cast();
        return LvalueRef::bind((value).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    pub __node_: Ptr<std___cpp2rust_tree_node_int_>,
    #[offset(8)]
    #[byte_size(8)]
    pub __allocator_: Ptr<CxxAllocator<i32>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __node_).write(Ptr::<std___cpp2rust_tree_node_int_>::null());
        field!(other, __allocator_).write(Ptr::<CxxAllocator<i32>>::null());
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut node: Ptr<std___cpp2rust_tree_node_int_> = field!(this, __node_).cloned();
        field!(this, __node_).write(field!(other, __node_).cloned());
        field!(other, __node_).write((node).clone());
        let mut allocator: Ptr<CxxAllocator<i32>> = field!(this, __allocator_).cloned();
        field!(this, __allocator_).write(field!(other, __allocator_).cloned());
        field!(other, __allocator_).write((allocator).clone());
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind((other ).clone() )));
        if this != (other) {
            {
                std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(this, __node_).cloned()).is_null()) {
            {
                __cpp2rust_delete_32(
                    LvalueRef::bind(field!(this, __allocator_).cloned()),
                    field!(this, __node_).cloned(),
                )
            };
        }
        {
            let __p = field!(this, __allocator_).cloned();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: Ptr::<std___cpp2rust_tree_node_int_>::null(),
                __allocator_: Ptr::<CxxAllocator<i32>>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    #[offset(0)]
    #[byte_size(8)]
    pub position: std___cpp2rust_tree_iterator_int__true_,
    #[offset(8)]
    pub inserted: bool,
    #[offset(16)]
    #[byte_size(16)]
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_link {
    #[offset(0)]
    #[byte_size(8)]
    pub parent: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub left: Ptr<std___cpp2rust_tree_link>,
    #[offset(16)]
    #[byte_size(8)]
    pub right: Ptr<std___cpp2rust_tree_link>,
    #[offset(24)]
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        {
            std___cpp2rust_tree_link {
                parent: Ptr::<std___cpp2rust_tree_link>::null(),
                left: Ptr::<std___cpp2rust_tree_link>::null(),
                right: Ptr::<std___cpp2rust_tree_link>::null(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_tree_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std___cpp2rust_tree_node_int_ {
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(28)]
    pub value: i32,
}
pub fn __cpp2rust_tree_next_147(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if !((field!(link, right).cloned()).is_null()) {
        link = field!(link, right).cloned();
        'loop_: while !((field!(link, left).cloned()).is_null()) {
            link = field!(link, left).cloned();
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, right).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return if { field!(link, right).cloned() } != { (parent).clone() } {
        (parent).clone()
    } else {
        (link).clone()
    };
}
pub fn __cpp2rust_tree_previous_148(
    mut link: Ptr<std___cpp2rust_tree_link>,
) -> Ptr<std___cpp2rust_tree_link> {
    if (field!(link, red).read())
        && (((field!(link, parent).cloned()).is_null())
            || ({ field!(field!(link, parent).cloned(), parent).cloned() } == { (link).clone() }))
    {
        return field!(link, right).cloned();
    }
    if !((field!(link, left).cloned()).is_null()) {
        link = field!(link, left).cloned();
        'loop_: while !((field!(link, right).cloned()).is_null()) {
            link = field!(link, right).cloned();
        }
        return (link).clone();
    }
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(link, parent).cloned();
    'loop_: while { (link).clone() } == { field!(parent, left).cloned() } {
        link = (parent).clone();
        parent = field!(parent, parent).cloned();
    }
    return (parent).clone();
}
pub fn __cpp2rust_tree_replace_149(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut from: Ptr<std___cpp2rust_tree_link>,
    mut to: Ptr<std___cpp2rust_tree_link>,
) {
    let mut parent: Ptr<std___cpp2rust_tree_link> = field!(from, parent).cloned();
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((to).clone());
    } else if { (from).clone() } == { field!(parent, left).cloned() } {
        field!(parent, left).write((to).clone());
    } else {
        field!(parent, right).write((to).clone());
    }
    if !((to).is_null()) {
        field!(to, parent).write((parent).clone());
    }
}
pub fn __cpp2rust_tree_rotate_left_150(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_149((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_151(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_149((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_152(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut parent: Ptr<std___cpp2rust_tree_link>,
    mut left: bool,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    field!(link, parent).write((parent).clone());
    field!(link, left).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, right).write(Ptr::<std___cpp2rust_tree_link>::null());
    field!(link, red).write(true);
    if { (parent).clone() } == { (header).clone() } {
        field!(header, parent).write((link).clone());
        field!(header, left).write((link).clone());
        field!(header, right).write((link).clone());
    } else if left {
        field!(parent, left).write((link).clone());
        if { (parent).clone() } == { field!(header, left).cloned() } {
            field!(header, left).write((link).clone());
        }
    } else {
        field!(parent, right).write((link).clone());
        if { (parent).clone() } == { field!(header, right).cloned() } {
            field!(header, right).write((link).clone());
        }
    }
    'loop_: while ({ (link).clone() } != { field!(header, parent).cloned() })
        && (field!(field!(link, parent).cloned(), red).read())
    {
        parent = field!(link, parent).cloned();
        let mut grandparent: Ptr<std___cpp2rust_tree_link> = field!(parent, parent).cloned();
        let mut parent_left: bool = { (parent).clone() } == { field!(grandparent, left).cloned() };
        let mut uncle: Ptr<std___cpp2rust_tree_link> = if parent_left {
            field!(grandparent, right).cloned()
        } else {
            field!(grandparent, left).cloned()
        };
        if (!((uncle).is_null())) && (field!(uncle, red).read()) {
            field!(parent, red).write(false);
            field!(uncle, red).write(false);
            field!(grandparent, red).write(true);
            link = (grandparent).clone();
            continue 'loop_;
        }
        if parent_left {
            if { (link).clone() } == { field!(parent, right).cloned() } {
                {
                    __cpp2rust_tree_rotate_left_150((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_151((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_151((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_150((header).clone(), (grandparent).clone())
            };
        }
    }
    field!(field!(header, parent).cloned(), red).write(false);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_tree_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(
                    std___cpp2rust_tree_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_pointer();
        let __rhs = { __cpp2rust_tree_next_147(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_tree_iterator_int__true_ = (*this.upgrade().deref()).clone();
        let __rhs = { __cpp2rust_tree_next_147(field!(this, __link_).cloned()) };
        field!(this, __link_).write(__rhs);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: Ptr::<std___cpp2rust_tree_link>::null(),
            }
        }
    }
}
pub fn operator_eq_153(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_4_1(this: Ptr<Self>, mut first: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , mut last: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , ) { field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_int_ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_43_struct_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false__0 ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , ) }   ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    header_: Ptr<std___cpp2rust_tree_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    compare_: std_less_int_,
    #[offset(17)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_33 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_38 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , value: RvalueRef<i32 >, ) { let this = this.as_pointer(); let value = value.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_41 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: RvalueRef<i32 >, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let value = value.as_pointer(); { return { temporary!(__tmp_70: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_70,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_38 ( LvalueRef::bind(this.clone()) , __tmp_70.as_pointer() , RvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_83_int ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.const_cast();   { __cpp2rust_delete_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_71: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_71 = Rc::new(RefCell::new(  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_153 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_71.as_pointer() ) , ) }   ) } { 'for_body: {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_int ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut parent : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = (link ).clone() ;
left =   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return (parent ).clone() ;
} previous =   { __cpp2rust_tree_previous_148 ( (parent ).clone() , ) }   ;
} return if   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_152 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_int__true_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : Ptr< std___cpp2rust_tree_node_int_ > , ) -> std___cpp2rust_tree_iterator_int__true_ { let this = this.as_pointer(); { return { temporary!(__tmp_72: Value<(Value<std___cpp2rust_tree_iterator_int__true_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_72,   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_72.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_79_const_int_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_int_>(offset_of_field!(std___cpp2rust_tree_node_int_, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return (top ).clone() ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_struct_std_ranges_transform_view_class_std_ranges_chunk_view_class_std_ranges_iota_view_int__int_____class__lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false__0 ( this: LvalueRef<Self> , first : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , last : std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ , ) { let this = this.as_pointer(); let first : Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! (   { operator_eq_89 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   ) { { { temporary!(__tmp_73: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = this.clone(); let _hint: std___cpp2rust_tree_iterator_int__true_  =   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ; temporary!(__tmp_73 = Rc::new(RefCell::new(  { std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ))); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_41 ( LvalueRef::bind(__object) , _hint , RvalueRef ::bind ( __tmp_73.as_pointer() ) , ) }   } ;
} std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } fn __new_79_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_79_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_node_int_ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_83_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_int_ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return (bound ).clone() ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_35 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_set_int__std_less_int___std_allocator_int__ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
    }
    pub fn constructor_8_1(
        this: Ptr<Self>,
        mut __a0: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_,
        mut __a1: std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32____Iterator_false_,
    ) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_4_1(field_ptr!(this, __base), (__a0 ).clone() , (__a1 ).clone() ) ;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_75: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_vector__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_74 = Rc::new(RefCell::new({
                    temporary!(__tmp_75 = Rc::new(RefCell::new(0)));
                    temporary!(__tmp_76 = Rc::new(RefCell::new(5)));
                    std_ranges_views__Iota::operator_call_2_int_int(
                        LvalueRef::bind(iota_64.with(|v| v.as_pointer())),
                        RvalueRef::bind(__tmp_75.as_pointer()),
                        RvalueRef::bind(__tmp_76.as_pointer()),
                    )
                }))
            );
            temporary!(__tmp_77 = Rc::new(RefCell::new({ to_145() })));
            operator_bitor_71(
                v.clone(),
                RvalueRef::bind(__tmp_74.as_pointer()),
                RvalueRef::bind(__tmp_77.as_pointer()),
            )
        }
    });
    object!(wide, CxxVector<i64>, |wide| {
        temporary!(__tmp_78: Value<std_ranges_reverse_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_long__std_allocator_long____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_78 = Rc::new(RefCell::new({
                    operator_bitor_72(
                        LvalueRef::bind(v.as_pointer()),
                        LvalueRef::bind(reverse_126.with(|v| v.as_pointer())),
                    )
                }))
            );
            temporary!(__tmp_79 = Rc::new(RefCell::new({ to_143() })));
            operator_bitor_73(
                wide.clone(),
                RvalueRef::bind(__tmp_78.as_pointer()),
                RvalueRef::bind(__tmp_79.as_pointer()),
            )
        }
    });
    printf!(
        b"%zu %d %ld\n",
        { (*v.borrow()).size() },
        ({ (*v.borrow()).element(4_usize) }).read(),
        ({ (*wide.borrow()).element(0_usize) }).read()
    );
    object!(
        sums,
        std_set_int__std_less_int___std_allocator_int__,
        |sums| {
            temporary!(__tmp_83: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_84: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_82: Value<std_ranges_iota_view_int__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_85: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_81: Value<std_ranges_chunk_view_std_ranges_iota_view_int__int__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_87: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_20_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_80: Value<std_ranges_transform_view_std_ranges_chunk_view_std_ranges_iota_view_int__int_____lambda_at_ranges_piped_to_containers_cpp_20_32__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_89: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To2_std_set__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_80 = Rc::new(RefCell::new({
                        temporary!(
                            __tmp_81 = Rc::new(RefCell::new({
                                temporary!(
                                    __tmp_82 = Rc::new(RefCell::new({
                                        temporary!(__tmp_83 = Rc::new(RefCell::new(0)));
                                        temporary!(__tmp_84 = Rc::new(RefCell::new(7)));
                                        std_ranges_views__Iota::operator_call_2_int_int(
                                            LvalueRef::bind(iota_64.with(|v| v.as_pointer())),
                                            RvalueRef::bind(__tmp_83.as_pointer()),
                                            RvalueRef::bind(__tmp_84.as_pointer()),
                                        )
                                    }))
                                );
                                temporary!(
                                    __tmp_85 = Rc::new(RefCell::new({
                                        temporary!(__tmp_86 = Rc::new(RefCell::new(3)));
                                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(chunk_130.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_86.as_pointer() ) , )
                                    }))
                                );
                                operator_bitor_74(
                                    RvalueRef::bind(__tmp_82.as_pointer()),
                                    RvalueRef::bind(__tmp_85.as_pointer()),
                                )
                            }))
                        );
                        temporary!(
                            __tmp_87 = Rc::new(RefCell::new({
                                temporary!(__tmp_88 = Rc::new(RefCell::new(lambda! ( Generic , { } , | part : std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ , | -> i32 { let part : Value<std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(part)) ;
let mut sum : i32 = 0 ;
;
;
{ ;
let __begin0 : Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(part .as_pointer() ) , ) }   )) ;
;
;
let __end0 : Value<std_ranges_iota_view_int__int___Iterator > = Rc::new(RefCell::new(  { std_ranges_subrange_std_ranges_iota_view_int__int___Iterator__std_ranges_iota_view_int__int___Iterator__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(part .as_pointer() ) , ) }   )) ;
;
;
'loop_: while ! (   { operator_eq_59 ( LvalueRef ::bind ( __begin0 .as_pointer() ) , LvalueRef ::bind ( __end0 .as_pointer() ) , ) }   ) { 'for_body: { let mut x : i32 =   { std_ranges_iota_view_int__int___Iterator :: operator_deref ( LvalueRef::bind(__begin0 .as_pointer() ) , ) }   ;
;
;
sum += x ;
} std_ranges_iota_view_int__int___Iterator :: operator_inc_5 ( LvalueRef::bind(__begin0 .as_pointer() ) , ) ;
} } return sum ;
} ) )));
                                std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_20_32_ ( LvalueRef::bind(field_ptr!(transform_100.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_88.as_pointer() ) , )
                            }))
                        );
                        operator_bitor_75(
                            RvalueRef::bind(__tmp_81.as_pointer()),
                            RvalueRef::bind(__tmp_87.as_pointer()),
                        )
                    }))
                );
                temporary!(__tmp_89 = Rc::new(RefCell::new({ to_146() })));
                operator_bitor_76(
                    sums.clone(),
                    RvalueRef::bind(__tmp_80.as_pointer()),
                    RvalueRef::bind(__tmp_89.as_pointer()),
                )
            }
        }
    );
    {
        let __begin1: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(field_ptr!(sums .as_pointer() , __base) ) , )
        }));
        let __end1: Value<std___cpp2rust_tree_iterator_int__true_> = Rc::new(RefCell::new({
            std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(field_ptr!(sums .as_pointer() , __base) ) , )
        }));
        'loop_: while !({
            operator_eq_153(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x: i32 = ({
                    std___cpp2rust_tree_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .const_cast()
                .read();
                printf!(b"%d ", x);
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    let text: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b,a,b")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_text = DestroyGuard::new(&text);
    object!(words, CxxVector<Vec<i8>>, |words| {
        temporary!(__tmp_93: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Split__char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_91: Value<std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<FnPtr<Generic> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_piped_to_containers_cpp_32_60__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_90: Value<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_90, {
                temporary!(__tmp_91, {
                    temporary!(
                        __tmp_92 = Rc::new(RefCell::new({
                            temporary!(__tmp_93 = Rc::new(RefCell::new(',' as i8)));
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Split_ :: operator_call_1_char ( LvalueRef::bind(field_ptr!(split_118.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_93.as_pointer() ) , )
                        }))
                    );
                    operator_bitor_77(
                        __tmp_91.as_pointer(),
                        LvalueRef::bind(text.as_pointer()),
                        RvalueRef::bind(__tmp_92.as_pointer()),
                    )
                });
                temporary!(
                    __tmp_94 = Rc::new(RefCell::new({
                        let __object = field_ptr!(transform_100.with(|v| v.as_pointer()), __base);
                        temporary!(__tmp_95 = Rc::new(RefCell::new(lambda! ( Generic , { } , | __return: Ptr< Vec<i8> > , word : std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ , | { let word : Value<std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ >  = Rc::new(RefCell::new(word)) ;
{ temporary!(__tmp_96: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_97: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_98: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_96,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(word .as_pointer() ) , __tmp_96.as_pointer() , ) }   ); temporary!(__tmp_97,   { std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(word .as_pointer() ) , __tmp_97.as_pointer() , ) }   ); temporary!(__tmp_98 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))); basic_string_construct_60 ( __return.clone() , ParameterObject::bind(__tmp_96.as_pointer()) , ParameterObject::bind(__tmp_97.as_pointer()) , LvalueRef ::bind ( __tmp_98.as_pointer() ) , ) }   } ;
return ;
;
} ) )));
                        std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_32_60_ ( LvalueRef::bind(__object) , RvalueRef ::bind ( __tmp_95.as_pointer() ) , )
                    }))
                );
                operator_bitor_78(
                    __tmp_90.as_pointer(),
                    RvalueRef::bind(__tmp_91.as_pointer()),
                    RvalueRef::bind(__tmp_94.as_pointer()),
                )
            });
            temporary!(__tmp_99 = Rc::new(RefCell::new({ to_144() })));
            operator_bitor_79(
                words.clone(),
                RvalueRef::bind(__tmp_90.as_pointer()),
                RvalueRef::bind(__tmp_99.as_pointer()),
            )
        }
    });
    printf!(
        b"%zu %s\n",
        { (*words.borrow()).size() },
        ({ (*words.borrow()).element(1_usize) }).decay()
    );
    object!(odd,  std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25___  , |odd| { temporary!(__tmp_102: Value<FnPtr<fn(i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_101: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Filter___lambda_at_ranges_piped_to_containers_cpp_39_25__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_100: Value<std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_100,   { temporary!(__tmp_101 = Rc::new(RefCell::new(  { temporary!(__tmp_102 = Rc::new(RefCell::new(FnPtr::<fn(i32 ,) -> bool >::new ( | mut x : i32 , | -> bool { { return   ( x % 2 ) != 0   ;
} } ) ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Filter_ :: operator_call_1_class__lambda_at_ranges_piped_to_containers_cpp_39_25_ ( LvalueRef::bind(field_ptr!(filter_88.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_102.as_pointer() ) , ) }   ))); operator_bitor_80 ( __tmp_100.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , RvalueRef ::bind ( __tmp_101.as_pointer() ) , ) }   ); operator_bitor_81 ( odd.clone() , RvalueRef ::bind ( __tmp_100.as_pointer() ) , LvalueRef ::bind ( reverse_126.with(|v| v.as_pointer()) ) , ) }    });
    const _: () = assert!(!(false), "!std::ranges::sized_range<decltype(odd)>");;
    const _: () = assert!(
        true,
        "std::sized_sentinel_for<std::reverse_iterator<int *>,\n                                        std::reverse_iterator<const int *>>"
    );;
    {
        temporary!(__tmp_105: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Take__int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____ > = temporary!(__tmp_103,   { temporary!(__tmp_104 = Rc::new(RefCell::new(  { temporary!(__tmp_105 = Rc::new(RefCell::new(5 ))); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ :: operator_call_1_int ( LvalueRef::bind(field_ptr!(take_111.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_105.as_pointer() ) , ) }   ))); operator_bitor_82 ( __tmp_103.as_pointer() , LvalueRef ::bind ( odd .as_pointer() ) , RvalueRef ::bind ( __tmp_104.as_pointer() ) , ) }   ) ;
        let __begin1 : Value<std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ > = Rc::new(RefCell::new(  { std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::begin_5 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_piped_to_containers_cpp_39_25______Sentinel_false_ > = Rc::new(RefCell::new(  { std_ranges_take_view_std_ranges_reverse_view_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____::end_7 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_101(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut x : i32 =  (  { std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ :: operator_deref_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) }   ).as_pointer().read()  ;
                printf!(b"%d ", x);
            }
            std_counted_iterator_std_reverse_iterator_std_ranges_filter_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_piped_to_containers_cpp_39_25____Iterator__ :: operator_inc_11 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%td\n", {
            temporary!(
                __tmp_106 = Rc::new(RefCell::new({
                    temporary!(__tmp_107 = Rc::new(RefCell::new((*v.borrow()).end())));
                    make_move_iterator_8(ParameterObject::bind(__tmp_107.as_pointer()))
                }))
            );
            temporary!(
                __tmp_108 = Rc::new(RefCell::new({
                    temporary!(__tmp_109 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    make_move_iterator_8(ParameterObject::bind(__tmp_109.as_pointer()))
                }))
            );
            operator_sub_7(
                LvalueRef::bind(__tmp_106.as_pointer()),
                LvalueRef::bind(__tmp_108.as_pointer()),
            )
        })
    };
    0
}
pub fn ref_85(object: LvalueRef<FnPtr<fn(i32) -> bool>>) -> Ptr<FnPtr<fn(i32) -> bool>> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_19(
    wrapper: LvalueRef<Const<Ptr<FnPtr<fn(i32) -> bool>>>>,
    args: LvalueRef<i32>,
) -> bool {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return {
        __invoke_20(
            LvalueRef::bind({ (*wrapper.upgrade().deref()).clone() }),
            LvalueRef::bind((args).clone()),
        )
    };
}
pub fn basic_string_construct_60(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_110 = {
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_110);
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn vector_reserve_range_154(
    _a0: LvalueRef<CxxVector<i32>>,
    _a1: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    _a2: LvalueRef<Const<std_ranges_iota_view_int__int___Iterator>>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_reserve_range_155(
    _a0: LvalueRef<CxxVector<Vec<i8>>>,
    _a1: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    _a2: LvalueRef<Const<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_construct_values_136(
    __return: Ptr<CxxVector<i32>>,
    first: std_ranges_iota_view_int__int___Iterator,
    last: std_ranges_iota_view_int__int___Iterator,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    let first: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(first));
    let last: Value<std_ranges_iota_view_int__int___Iterator> = Rc::new(RefCell::new(last));
    object!(result, CxxVector<i32>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_154(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while !({
        operator_eq_59(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            CxxVector::emplace_back((result.as_pointer()).bind_lvalue(), {
                std_ranges_iota_view_int__int___Iterator::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            });
        }
        std_ranges_iota_view_int__int___Iterator::operator_inc_5(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn vector_construct_values_140(
    __return: Ptr<CxxVector<Vec<i8>>>,
    first : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_,
    last : std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    let first : Value<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ >  = Rc::new(RefCell::new(last)) ;
    object!(result, CxxVector<Vec<i8>>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_155(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while !({
        operator_eq_95(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                temporary!(__tmp_111: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::emplace_back((result .as_pointer() ).bind_lvalue(), (<RvalueRef<Vec<i8> >>::bind(temporary!(__tmp_111, std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , __tmp_111.as_pointer() , ) ) ),))
            };
        }
        std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Swappable for std_ranges_iota_view_int__int___Iterator {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_ranges_iota_view_int__int___Iterator {
    type IndirectionResult = i32;
    fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_5(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_ranges_iota_view_int__int___Iterator {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_ranges_iota_view_int__int___Iterator {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type IndirectionResult = LvalueRef<i32 >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<i32 > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type IndirectionResult = Vec<i8> ; fn indirection ( a: LvalueRef<Const<Self >>, ) -> Vec<i8> { let a = a.const_cast(); { let __v: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Self :: operator_deref ( LvalueRef::bind((a ).clone()) , __v.as_pointer() , ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_ranges_iota_view_int__int___Iterator {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_ranges_iota_view_int__int___Iterator
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_59(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_ranges_iota_view_int__int___Iterator
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_59(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! (   { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_95 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! (   { operator_eq_95 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char_____lambda_at_ranges_piped_to_containers_cpp_32_60____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Swappable for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type IndirectionResult = std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ ; fn indirection ( a: LvalueRef<Const<Self >>, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_______gnu_cxx___normal_iterator_char_ptr__std_basic_string_char__std_char_traits_char___std_allocator_char_____std_ranges_subrange_kind_sized_ { let a = a.const_cast();   { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_5 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_6 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_split_view_std_ranges_ref_view_std_basic_string_char____std_ranges_single_view_char____Iterator { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (RvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = default_sentinel_0.with(|_| ());
    let _ = begin_39.with(|_| ());
    let _ = end_40.with(|_| ());
    let _ = size_41.with(|_| ());
    let _ = empty_42.with(|_| ());
    let _ = data_43.with(|_| ());
    let _ = cbegin_44.with(|_| ());
    let _ = cend_45.with(|_| ());
    let _ = advance_47.with(|_| ());
    let _ = distance_48.with(|_| ());
    let _ = prev_49.with(|_| ());
    let _ = __is_span_50.with(|_| ());
    let _ = __is_span_51.with(|_| ());
    let _ = _S_store_size_52.with(|_| ());
    let _ = _S_store_size_53.with(|_| ());
    let _ = __is_subrange_56.with(|_| ());
    let _ = find_if_57.with(|_| ());
    let _ = search_58.with(|_| ());
    let _ = single_63.with(|_| ());
    let _ = iota_64.with(|_| ());
    let _ = _S_has_simple_call_op_83.with(|_| ());
    let _ = all_84.with(|_| ());
    let _ = _S_arity_86.with(|_| ());
    let _ = _S_has_simple_extra_args_87.with(|_| ());
    let _ = filter_88.with(|_| ());
    let _ = _S_arity_98.with(|_| ());
    let _ = _S_has_simple_extra_args_99.with(|_| ());
    let _ = transform_100.with(|_| ());
    let _ = __is_empty_view_102.with(|_| ());
    let _ = __is_empty_view_103.with(|_| ());
    let _ = __is_basic_string_view_104.with(|_| ());
    let _ = __is_basic_string_view_105.with(|_| ());
    let _ = __is_iota_view_106.with(|_| ());
    let _ = __is_iota_view_107.with(|_| ());
    let _ = __is_repeat_view_108.with(|_| ());
    let _ = _S_arity_109.with(|_| ());
    let _ = _S_has_simple_extra_args_110.with(|_| ());
    let _ = take_111.with(|_| ());
    let _ = _S_arity_112.with(|_| ());
    let _ = _S_has_simple_extra_args_113.with(|_| ());
    let _ = _S_arity_116.with(|_| ());
    let _ = _S_has_simple_extra_args_117.with(|_| ());
    let _ = split_118.with(|_| ());
    let _ = _S_needs_cached_begin_119.with(|_| ());
    let _ = _S_needs_cached_begin_120.with(|_| ());
    let _ = __is_reversible_subrange_121.with(|_| ());
    let _ = __is_reversible_subrange_122.with(|_| ());
    let _ = __is_reverse_view_123.with(|_| ());
    let _ = __is_reverse_view_124.with(|_| ());
    let _ = _S_has_simple_call_op_125.with(|_| ());
    let _ = reverse_126.with(|_| ());
    let _ = _S_arity_128.with(|_| ());
    let _ = _S_has_simple_extra_args_129.with(|_| ());
    let _ = chunk_130.with(|_| ());
    let _ = __toable_131.with(|_| ());
    let _ = __toable_132.with(|_| ());
    let _ = __toable_133.with(|_| ());
    let _ = __toable_134.with(|_| ());
}
