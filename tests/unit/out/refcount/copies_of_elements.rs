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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { pub  fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , ) { field!(this, base_).write((base ).clone() ); } pub fn base ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return this .with(|__s| __s . base_ .clone()) ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(this .with(|__s| __s . base_ .clone()) )) ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(position .as_pointer() ) , ) ;
return LvalueRef ::bind ( (( { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) } ) ).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > { let this = this.as_pointer(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = this.as_pointer(); let mut old : std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ = (( * this .upgrade().deref() ) ).clone() ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_dec_8 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return old ;
} pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > { let this = this.as_pointer(); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_array_int__2___false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std___cpp2rust_list_iterator_std_array_int__2___false_,
    ) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Box<[i32]>> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_std_array_int__2___false_> =
            Rc::new(RefCell::new(this.with(|__s| __s.base_.clone())));
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_std_array_int__2___false_::operator_deref(
                    LvalueRef::bind(position.as_pointer()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>
    {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this = this.as_pointer();
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ =
            (*this.upgrade().deref()).clone();
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_dec_8(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return old;
    }
    pub fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>
    {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_std_array_int__2___false_::operator_inc_6(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Box<[i32]>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_std_array_int__2___true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___true__
{
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Const<Box<[i32]>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_array_int__2___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___false__
{
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Box<[i32]>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_array_int__2___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_array_int__2___true__
{
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Const<Box<[i32]>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_P__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_list_iterator_P__false_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_P__false_> =
            Rc::new(RefCell::new(this.with(|__s| __s.base_.clone())));
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_P__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this = this.as_pointer();
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ =
            (*this.upgrade().deref()).clone();
        std___cpp2rust_list_iterator_P__false_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return old;
    }
    pub fn operator_dec_10(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_P__false_::operator_inc_6(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<P>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_P__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_P__false__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<P>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_P__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_P__true__ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ >>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::base ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::base ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
}
pub fn operator_eq_2(
    a: LvalueRef<
        Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>,
    >,
    b: LvalueRef<
        Const<std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_2: Value<std___cpp2rust_list_iterator_std_array_int__2___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_std_array_int__2___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::base ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::base ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(__tmp_2.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_P__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_P__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::base(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                ))
            );
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::base(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                ))
            );
            operator_eq_5(
                LvalueRef::bind(__tmp_4.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: LvalueRef<Vec<i8> >, rest: RvalueRef<i32 >, ) { let first = first.as_pointer(); let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write((((*first.upgrade().deref()) ) ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(32)]
    pub element: Vec<i8>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ > ) -> Ptr< std___cpp2rust_tuple_elements_1__int_ >  { (__p).map_non_null(|__p| field_ptr!(__p, __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_1__int_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_1__int_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base))) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {  fn upcast(__p: Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ > ) -> Ptr< std___cpp2rust_tuple_elements_2_ >  { (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base)) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_> for std___cpp2rust_tuple_elements_2_ {  fn downcast(__p: Ptr< std___cpp2rust_tuple_elements_2_ > ) -> Ptr< std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(std___cpp2rust_tuple_elements_1__int_, __base)).derived_ptr::<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_>(offset_of_field!(std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_, __base))) } }
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
impl std___cpp2rust_tuple_elements_1__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_2_>::default());
        field!(this, element).write((first.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_1__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_2_,
    #[offset(0)]
    pub element: i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_1__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_2_ {}
impl std___cpp2rust_tuple_elements_2_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_2_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Box<[i32]>>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        {
            (field_ptr!(this, element))
                .write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (field_ptr!(this, element)).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((first.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub element: Box<[i32]>,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_>
    for std___cpp2rust_tuple_elements_0__std_array_int__2___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>
    for std___cpp2rust_tuple_elements_1__int_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_array_int__2___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
                    __base
                ),
            )
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__std_array_int__2___int_
{
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>
    for std___cpp2rust_tuple_elements_2_
{
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__std_array_int__2___int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>(
                offset_of_field!(
                    std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
                    __base
                ),
            )
        })
    }
}
impl std___cpp2rust_tuple_elements_0__std_array_int__2___int_ {}
impl std___cpp2rust_tuple_elements_0__P__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<P>,
        rest: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        let rest = rest.as_pointer();
        std___cpp2rust_tuple_elements_1__int_::constructor_2_1(
            field_ptr!(this, __base),
            tag,
            RvalueRef::bind((rest).clone()),
        );
        field!(this, element).write((*first.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_tuple_elements_0__P__int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: std___cpp2rust_tuple_elements_1__int_,
    #[offset(8)]
    #[byte_size(40)]
    pub element: P,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_> for std___cpp2rust_tuple_elements_0__P__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__P__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_1__int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__P__int_> for std___cpp2rust_tuple_elements_1__int_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_1__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__P__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_0__P__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__P__int_,
                __base
            ))
        })
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__P__int_ {
    fn upcast(
        __p: Ptr<std___cpp2rust_tuple_elements_0__P__int_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_2_> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__P__int_> for std___cpp2rust_tuple_elements_2_ {
    fn downcast(
        __p: Ptr<std___cpp2rust_tuple_elements_2_>,
    ) -> Ptr<std___cpp2rust_tuple_elements_0__P__int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_tuple_elements_1__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_1__int_,
                __base
            ))
            .derived_ptr::<std___cpp2rust_tuple_elements_0__P__int_>(offset_of_field!(
                std___cpp2rust_tuple_elements_0__P__int_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_tuple_elements_0__P__int_ {
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__P__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        P::constructor_3(
            field_ptr!(this, element),
            RvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_6(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_7(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_array_int__2___int_>,
) -> LvalueRef<Box<[i32]>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_8(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__P__int_>,
) -> LvalueRef<P> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Vec<i8>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , LvalueRef::bind((values_0 ).clone() ), RvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(40)]
pub struct std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { #[offset(0)] #[byte_size(40)] pub __elements : std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ , }
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
}
impl std_tuple_std_array_int__2___int_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        values_0: LvalueRef<Box<[i32]>>,
        values_1: RvalueRef<i32>,
    ) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_array_int__2___int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct std_tuple_std_array_int__2___int_ {
    #[offset(0)]
    #[byte_size(12)]
    pub __elements: std___cpp2rust_tuple_elements_0__std_array_int__2___int_,
}
impl std_tuple_P__int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: LvalueRef<P>, values_1: RvalueRef<i32>) {
        let values_0 = values_0.as_pointer();
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__P__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind((values_0).clone()),
            RvalueRef::bind((values_1).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, Destructible)]
#[byte_size(48)]
pub struct std_tuple_P__int_ {
    #[offset(0)]
    #[byte_size(48)]
    pub __elements: std___cpp2rust_tuple_elements_0__P__int_,
}
impl std_tuple_P__int_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_P__int_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__P__int_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
pub fn get_9(
    t: LvalueRef<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    >,
) -> LvalueRef<Vec<i8>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_6(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_10(t: LvalueRef<std_tuple_std_array_int__2___int_>) -> LvalueRef<Box<[i32]>> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_7(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_11(t: LvalueRef<std_tuple_P__int_>) -> LvalueRef<P> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_8(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn __cpp2rust_new_node_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_13(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_14(
    allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    args: LvalueRef<Const<Box<[i32]>>>,
) -> Ptr<std___cpp2rust_list_node_std_array_int__2__> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_std_array_int__2__ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_std_array_int__2__::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_15(
    allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    args: LvalueRef<Const<Box<[i32]>>>,
) -> Ptr<Box<[i32]>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<Box<[i32]> as ZeroInitialization>::zero_init());
            {
                (__p.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                let __p: Ptr<i32> = (__p.clone()).decay();
                for __i in 0..2 {
                    Constructor::construct(
                        __p.offset(__i),
                        ((args.decay()).offset(__i).bind_lvalue_const(),),
                    );
                }
            };
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_16(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> Ptr<std___cpp2rust_list_node_P_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_P_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_P_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_17(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> Ptr<P> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_18(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_13(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_19(
    allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    args: LvalueRef<Const<Box<[i32]>>>,
) -> Ptr<Box<[i32]>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_15(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_20(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    args: LvalueRef<Const<P>>,
) -> Ptr<P> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_17(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_21(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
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
pub fn __cpp2rust_delete_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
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
pub fn __cpp2rust_delete_23(
    allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    mut object: Ptr<std___cpp2rust_list_node_std_array_int__2__>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    mut object: Ptr<Box<[i32]>>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
    mut object: Ptr<std___cpp2rust_list_node_P_>,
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
pub fn __cpp2rust_delete_26(allocator: LvalueRef<Const<CxxAllocator<P>>>, mut object: Ptr<P>) {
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_array_int__2___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Box<[i32]>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_array_int__2___false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_array_int__2___false_ {
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Box<[i32]>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_array_int__2___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Box<[i32]>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_array_int__2___true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_array_int__2___true_ {
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Const<Box<[i32]>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_P__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<P>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_P__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_P__false_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<P>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_P__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<P>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_P__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_5_1(this: Ptr<Self>, first: ParameterObject<RandomAccessIterator<Vec<i8>> >, last: ParameterObject<RandomAccessIterator<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let first = first.as_pointer(); let last = last.as_pointer(); let allocator = allocator.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() ); { temporary!(__tmp_6: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_6, Constructor::construct((__tmp_6.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_7, Constructor::construct((__tmp_7.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_6.as_pointer()) , ParameterObject::bind(__tmp_7.as_pointer()) , ) } ) } ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) , ) } ) ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) , ) } ) ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) } ) ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ( this .with(|__s| __s . size_ ) < this .with(|__s| __s . capacity_ ) ) { ;
return ;
;
} let mut capacity : usize = if ( this .with(|__s| __s . capacity_ ) == 0_usize ) { 8_usize } else { ( this .with(|__s| __s . capacity_ ) ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while ( i < this .with(|__s| __s . size_ ) ) { 'for_body: { elem!(slots , i ) .write( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} i . prefix_inc () ;
} } this .with(|__s| __s . slots_ .clone()) .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) } ) ;
elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_element_18 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} fn __append_70_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char_____ ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<Vec<i8>> > , last : ParameterObject<RandomAccessIterator<Vec<i8>> > , ) { let first = first.as_pointer(); let last = last.as_pointer(); let this = this.as_pointer(); 'loop_: while NotEqualComparable::is_not_equal(((first ).clone()).bind_lvalue_const(), ((last ).clone()).bind_lvalue_const()) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) } ) ;
PrefixIncrement::prefix_increment(((first ).clone()).bind_lvalue()).as_pointer() ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
        last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
        allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<Box<[i32]>>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_8,
                    Constructor::construct(
                        (__tmp_8.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_9,
                    Constructor::construct(
                        (__tmp_9.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_deque_std_array_int__2___std_allocator_std_array_int__2___::__append_70_class___gnu_cxx___normal_iterator_struct_std_array_int__2__ptr__class_std_vector_struct_std_array_int__2_____ ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_8.as_pointer()) , ParameterObject::bind(__tmp_9.as_pointer()) , )
            })
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Box<[i32]>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Box<[i32]>>,
}
impl std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Box<[i32]>>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_array_int__2___std_allocator_std_array_int__2___::__new_63_const_struct_std_array_int__2__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                }),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({
                std_deque_std_array_int__2___std_allocator_std_array_int__2___::pop_front(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_24(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<Box<[i32]>>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Box<[i32]>>::null())
                .collect::<Box<[Ptr<Box<[i32]>>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        ({
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::__reserve_one(
                LvalueRef::bind(this.clone()),
            )
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __new_63_const_struct_std_array_int__2__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Box<[i32]>>>,
    ) -> Ptr<Box<[i32]>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_19(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __append_70_class___gnu_cxx___normal_iterator_struct_std_array_int__2__ptr__class_std_vector_struct_std_array_int__2_____(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
        last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            ({
                std_deque_std_array_int__2___std_allocator_std_array_int__2___::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
    }
}
impl Destructible for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::clear(LvalueRef::bind(
                this.clone(),
            ))
        });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_deque_P__std_allocator_P__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<P>>,
        last: ParameterObject<RandomAccessIterator<P>>,
        allocator: LvalueRef<Const<CxxAllocator<P>>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<P>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            temporary!(__tmp_10: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_10,
                    Constructor::construct(
                        (__tmp_10.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        (__tmp_11.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                std_deque_P__std_allocator_P__::__append_70_class___gnu_cxx___normal_iterator_struct_P_ptr__class_std_vector_struct_P___ ( LvalueRef::bind(this.clone()) , ParameterObject::bind(__tmp_10.as_pointer()) , ParameterObject::bind(__tmp_11.as_pointer()) , )
            })
        };
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_P__std_allocator_P__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<P>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<P>,
}
impl std_deque_P__std_allocator_P__ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<P>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_P__std_allocator_P__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_P__std_allocator_P__::__new_63_const_struct_P_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_P__std_allocator_P__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_P__std_allocator_P__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<P>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_26(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<P>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<P>::null())
                .collect::<Box<[Ptr<P>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<P>) {
        let this = this.as_pointer();
        ({ std_deque_P__std_allocator_P__::__reserve_one(LvalueRef::bind(this.clone())) });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __new_63_const_struct_P_ref(this: LvalueRef<Self>, args: LvalueRef<Const<P>>) -> Ptr<P> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __append_70_class___gnu_cxx___normal_iterator_struct_P_ptr__class_std_vector_struct_P___(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<P>>,
        last: ParameterObject<RandomAccessIterator<P>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        'loop_: while NotEqualComparable::is_not_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            ({
                std_deque_P__std_allocator_P__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            });
            PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
        }
    }
}
impl Destructible for std_deque_P__std_allocator_P__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_P__std_allocator_P__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.name_.clone());
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0);
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = (14695981039346656037_u64 as usize);
        {
            let mut c: Ptr<i8> = this.with(|__s| __s.name_.clone());
            'loop_: while (((c.read()) as i32) != 0) {
                'for_body: {
                    hash = ((({ hash } ^ { (((c.read()) as u8) as usize) }) as u64)
                        .wrapping_mul((1099511628211_u64 as u64))
                        as usize);
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return (({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0);
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = this.with(|__s| __s.name_.clone());
        let mut b: Ptr<i8> = other.with(|__s| __s.name_.clone());
        'loop_: while (((a.read()) as i32) != 0)
            && ({ ((a.read()) as i32) } == { ((b.read()) as i32) })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return ({ (((a.read()) as u8) as i32) } - { (((b.read()) as u8) as i32) });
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
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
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
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl Upcast<std___cpp2rust_list_link>
    for std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___> for std___cpp2rust_list_link {  fn downcast(__p: Ptr< std___cpp2rust_list_link > ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >  { (__p).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) } }
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl std___cpp2rust_list_node_std_array_int__2__ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Box<[i32]>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        {
            (field_ptr!(this, value))
                .write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (field_ptr!(this, value)).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((args.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_std_array_int__2__ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(8)]
    #[array_len(2)]
    pub value: Box<[i32]>,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_std_array_int__2__ {
    fn upcast(
        __p: Ptr<std___cpp2rust_list_node_std_array_int__2__>,
    ) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_std_array_int__2__> for std___cpp2rust_list_link {
    fn downcast(
        __p: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_std_array_int__2__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_std_array_int__2__>(offset_of_field!(
                std___cpp2rust_list_node_std_array_int__2__,
                __base
            ))
        })
    }
}
impl std___cpp2rust_list_node_P_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<P>>) {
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
#[byte_size(56)]
pub struct std___cpp2rust_list_node_P_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(40)]
    pub value: P,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_P_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_P_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_P_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_P_>(offset_of_field!(
                std___cpp2rust_list_node_P_,
                __base
            ))
        })
    }
}
impl std___cpp2rust_list_node_P_ {
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_list_node_P_>) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write(((*_a0.upgrade().deref()).__base).clone());
        P::constructor_3(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_list_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . __link_ .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ = (( * this .upgrade().deref() ) ).clone() ;
;
;
field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . next .clone()) ) ;
return old ;
} pub fn operator_dec_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( this .with(|__s| __s . __link_ .clone()) .with(|__s| __s . previous .clone()) ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(other.with(|__s| __s . __link_ .clone()) ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_array_int__2___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_array_int__2___false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Box<[i32]>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field_ref!(
                (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_std_array_int__2__>(
                        offset_of_field!(std___cpp2rust_list_node_std_array_int__2__, __base),
                    )
                }),
                value
            )
            .as_pointer(),
        );
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_array_int__2___false_> {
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
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_std_array_int__2___false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_std_array_int__2___false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.previous.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Box<[i32]>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_std_array_int__2___true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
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
pub struct std___cpp2rust_list_iterator_std_array_int__2___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_array_int__2___true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_std_array_int__2___true_ {
    type DifferenceType = isize;
    type ValueType = Box<[i32]>;
    type Pointer = Ptr<Box<[i32]>>;
    type Reference = LvalueRef<Const<Box<[i32]>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_P__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_P__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone()))
                .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_P_>(
                    offset_of_field!(std___cpp2rust_list_node_P_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_P__false_> {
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
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_P__false_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_P__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.previous.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_P__false_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<P>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_P__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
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
pub struct std___cpp2rust_list_iterator_P__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_P__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_P__true_ {
    type DifferenceType = isize;
    type ValueType = P;
    type Pointer = Ptr<P>;
    type Reference = LvalueRef<Const<P>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_array_int__2___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_5(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_P__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() ); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
{ temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) } ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), this .with(|__s| __s . end_ .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rbegin_25 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::constructor_2(__v.as_pointer(), ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn rend_28 ( this: LvalueRef<Self> , ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { let this = this.as_pointer(); return { let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__::constructor_2(__v.as_pointer(), ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn back_38 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ref!((this .with(|__s| __s . end_ .clone()) .with(|__s| __s . previous .clone()) ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = this .with(|__s| __s . end_ .clone()) .with(|__s| __s . next .clone()) ;
;
;
'loop_: while ({ (link ).clone() } != { this .with(|__s| __s . end_ .clone())  }) { let mut next : Ptr< std___cpp2rust_list_link > = link .with(|__s| __s . next .clone()) ;
;
;
( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , ) } ) ;
link = (next ).clone() ;
} ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer(); ( { __cpp2rust_delete_21 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) } ) ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this .with(|__s| __s . end_ .clone()) , next) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this .with(|__s| __s . end_ .clone()) , previous) .write( this .with(|__s| __s . end_ .clone()) ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( next .with(|__s| __s . previous .clone()) ) ;
field!(next .with(|__s| __s . previous .clone()) , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn insert_52_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let mut before : Ptr< std___cpp2rust_list_link > = position . __link_ .with(|__s| __s . previous .clone()) ;
;
;
'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , ) } ) ;
first . prefix_inc () ;
} return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), before .with(|__s| __s . next .clone()) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.const_cast(); return ( { __cpp2rust_new_node_12 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) } ) ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . end_ .clone()) .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Box<[i32]>>,
}
impl std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<Box<[i32]>>>,
        allocator: LvalueRef<Const<CxxAllocator<Box<[i32]>>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({
            std_list_std_array_int__2___std_allocator_std_array_int__2___::__reset(LvalueRef::bind(
                this.clone(),
            ))
        });
        {
            temporary!(__tmp_13: Value<std___cpp2rust_list_iterator_std_array_int__2___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::insert_52_const_struct_std_array_int__2__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_array_int__2___true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_array_int__2___true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(( { std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , )
            })
        };
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_array_int__2___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_array_int__2___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<
                std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::constructor_2(__v.as_pointer(), ( { std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<
                std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__,
            > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__::constructor_2(__v.as_pointer(), ( { std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19 ( LvalueRef::bind(this.clone()) , ) } ) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<Box<[i32]>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field_ref!(
                (this
                    .with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()))
                .map_non_null(|__p| __p
                    .derived_ptr::<std___cpp2rust_list_node_std_array_int__2__>(offset_of_field!(
                        std___cpp2rust_list_node_std_array_int__2__,
                        __base
                    ))),
                value
            )
            .as_pointer(),
        );
    }
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<Box<[i32]>> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            field_ref!(
                (this
                    .with(|__s| __s.end_.clone())
                    .with(|__s| __s.previous.clone()))
                .map_non_null(|__p| __p
                    .derived_ptr::<std___cpp2rust_list_node_std_array_int__2__>(offset_of_field!(
                        std___cpp2rust_list_node_std_array_int__2__,
                        __base
                    ))),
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
                std_list_std_array_int__2___std_allocator_std_array_int__2___::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_std_array_int__2__>(
                            offset_of_field!(std___cpp2rust_list_node_std_array_int__2__, __base),
                        )
                    }),
                )
            });
            link = (next).clone();
        }
        ({
            std_list_std_array_int__2___std_allocator_std_array_int__2___::__reset(LvalueRef::bind(
                this.clone(),
            ))
        });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_std_array_int__2__>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_23(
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
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_array_int__2___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_struct_std_array_int__2__ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_std_array_int__2___true_,
        mut first: Ptr<Box<[i32]>>,
        mut last: Ptr<Box<[i32]>>,
    ) -> std___cpp2rust_list_iterator_std_array_int__2___false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (( { std_list_std_array_int__2___std_allocator_std_array_int__2___::__new_75_const_struct_std_array_int__2__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ).map_non_null(|__p| field_ptr!(__p, __base)) , )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_std_array_int__2___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_std_array_int__2___false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_struct_std_array_int__2__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Box<[i32]>>>,
    ) -> Ptr<std___cpp2rust_list_node_std_array_int__2__> {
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
impl Destructible for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_list_std_array_int__2___std_allocator_std_array_int__2___::clear(LvalueRef::bind(
                this.clone(),
            ))
        });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_P__std_allocator_P__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<P>,
}
impl std_list_P__std_allocator_P__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<P>>,
        allocator: LvalueRef<Const<CxxAllocator<P>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({ std_list_P__std_allocator_P__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_P__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_P__std_allocator_P__::insert_52_const_struct_P_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_P__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_P__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_14 = Rc::new(RefCell::new(
                                    ({
                                        std_list_P__std_allocator_P__::end_22(LvalueRef::bind(
                                            this.clone(),
                                        ))
                                    })
                                ))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    ({ (*values.upgrade().deref()).begin() }),
                    ({ (*values.upgrade().deref()).end() }),
                )
            })
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_P__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_P__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_P__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_P__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::constructor_2(
                __v.as_pointer(),
                ({ std_list_P__std_allocator_P__::end_22(LvalueRef::bind(this.clone())) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_P__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_P__false__::constructor_2(
                __v.as_pointer(),
                ({ std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(this.clone())) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this
                .with(|__s| __s.end_.clone())
                .with(|__s| __s.next.clone()))
            .map_non_null(
                |__p| __p.derived_ptr::<std___cpp2rust_list_node_P_>(offset_of_field!(
                    std___cpp2rust_list_node_P_,
                    __base
                ))
            ),
            value
        ));
    }
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (this
                .with(|__s| __s.end_.clone())
                .with(|__s| __s.previous.clone()))
            .map_non_null(
                |__p| __p.derived_ptr::<std___cpp2rust_list_node_P_>(offset_of_field!(
                    std___cpp2rust_list_node_P_,
                    __base
                ))
            ),
            value
        ));
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            ({
                std_list_P__std_allocator_P__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_P_>(offset_of_field!(
                            std___cpp2rust_list_node_P_,
                            __base
                        ))
                    }),
                )
            });
            link = (next).clone();
        }
        ({ std_list_P__std_allocator_P__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_P_>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_25(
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
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_P__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_P__false_::constructor_2(__v.as_pointer(), (link).clone());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_struct_P_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_P__true_,
        mut first: Ptr<P>,
        mut last: Ptr<P>,
    ) -> std___cpp2rust_list_iterator_P__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_P__std_allocator_P__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_P__std_allocator_P__::__new_75_const_struct_P_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_P__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_P__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_struct_P_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<P>>,
    ) -> Ptr<std___cpp2rust_list_node_P_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_node_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_list_P__std_allocator_P__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_P__std_allocator_P__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Vec<i8>>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(( { std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__new_block_40_class_std_basic_string_char_ ( (p ).clone() , FalseType , ) } ) );
        ({
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_this_44_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , (p ).clone() , )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    fn __new_block_40_class_std_basic_string_char_(
        mut p: Ptr<Vec<i8>>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((32usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return ( ({ let __p = Ptr::alloc(<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init()); std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1(__p.clone(), (p ).clone() ) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Vec<i8>>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_class_std_basic_string_char_(this: LvalueRef<Self>, mut p: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::__share_43_class_std_basic_string_char__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_std_array_int__2__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Box<[i32]>>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_).write(
            ({
                std_shared_ptr_std_array_int__2__::__new_block_40_struct_std_array_int__2_(
                    (p).clone(),
                    FalseType,
                )
            }),
        );
        ({
            std_shared_ptr_std_array_int__2__::__share_this_44_struct_std_array_int__2_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_std_array_int__2__ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_std_array_int__2__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Box<[i32]>> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    fn __new_block_40_struct_std_array_int__2_(
        mut p: Ptr<Box<[i32]>>,
        _a1: FalseType,
    ) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p = Ptr::alloc(
                        <std___pointer_block_std_array_int__2__ as ZeroInitialization>::zero_init(),
                    );
                    std___pointer_block_std_array_int__2__::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                p.delete();
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_std_array_int__2__struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<Box<[i32]>>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_std_array_int__2_(this: LvalueRef<Self>, mut p: Ptr<Box<[i32]>>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_std_array_int__2__::__share_43_struct_std_array_int__2__struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this.clone()) , (p ).clone() , FalseType , 0_i64 , )
        });
    }
}
impl Destructible for std_shared_ptr_std_array_int__2__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
impl std_shared_ptr_P_ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<P>) {
        field!(this, pointer_).write((p).clone());
        field!(this, block_)
            .write(({ std_shared_ptr_P_::__new_block_40_struct_P((p).clone(), FalseType) }));
        ({
            std_shared_ptr_P_::__share_this_44_struct_P(LvalueRef::bind(this.clone()), (p).clone())
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_shared_ptr_P_ {
    #[offset(0)]
    #[byte_size(8)]
    pointer_: Ptr<P>,
    #[offset(8)]
    #[byte_size(8)]
    block_: Ptr<std___control_block>,
}
impl std_shared_ptr_P_ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.pointer_.clone()));
    }
    fn __new_block_40_struct_P(mut p: Ptr<P>, _a1: FalseType) -> Ptr<std___control_block> {
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!((40usize > 0_usize), "sizeof(U) > 0");;
        match ::libcc2rs::catch::<Ptr<std___control_block>>(&["..."], || {
            return ::libcc2rs::Flow::Return(
                ({
                    let __p =
                        Ptr::alloc(<std___pointer_block_P_ as ZeroInitialization>::zero_init());
                    std___pointer_block_P_::constructor_1(__p.clone(), (p).clone());
                    __p
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                        __p.delete();
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    fn __share_43_struct_P_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: Ptr<P>,
        _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_pointer();
        let _a1: Value<FalseType> = Rc::new(RefCell::new(_a1));
    }
    fn __share_this_44_struct_P(this: LvalueRef<Self>, mut p: Ptr<P>) {
        let this = this.as_pointer();
        ({
            std_shared_ptr_P_::__share_43_struct_P_struct_std_integral_constant__Bool__false_(
                LvalueRef::bind(this.clone()),
                (p).clone(),
                FalseType,
                0_i64,
            )
        });
    }
}
impl Destructible for std_shared_ptr_P_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std___control_block::release(this.with(|__s| __s.block_.clone())) });
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct std___control_block {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___control_block_VTable>,
    #[offset(8)]
    pub uses: i64,
    #[offset(16)]
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast:
        fn(Ptr<std___control_block>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___control_block>),
    pub __destroy: fn(Ptr<std___control_block>),
    pub dispose: fn(LvalueRef<std___control_block>),
    pub deleter: fn(LvalueRef<std___control_block>, LvalueRef<Const<std_type_info>>) -> AnyPtr,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().dispose;
        __f(this)
    }
    pub fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> AnyPtr {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().deleter;
        __f(this, __a0)
    }
}
impl Polymorphic for std___control_block {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___control_block>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___control_block {
    fn delete_virtual(__p: Ptr<std___control_block>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(1_i64);
        field!(this, weak_uses).write(1_i64);
    }
    pub fn deleter(this: LvalueRef<Self>, _a0: LvalueRef<Const<std_type_info>>) -> AnyPtr {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        return AnyPtr::default();
    }
    pub fn acquire(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) + 1_i64));
        }
    }
    pub fn release(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, uses).write((block.with(|__s| __s.uses) - 1_i64));
            if (block.with(|__s| __s.uses) == 0_i64) {
                ({ std___control_block::dispose_virtual(LvalueRef::bind((block).clone())) });
                ({ std___control_block::release_weak((block).clone()) });
            }
        }
    }
    pub fn acquire_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) + 1_i64));
        }
    }
    pub fn release_weak(mut block: Ptr<std___control_block>) {
        if !((block).is_null()) {
            field!(block, weak_uses).write((block.with(|__s| __s.weak_uses) - 1_i64));
            if (block.with(|__s| __s.weak_uses) == 0_i64) {
                {
                    let __p = (block).clone();
                    if !__p.is_null() {
                        let __p = __p.clone();
                        let __f = __p.with(|__s| __s.__vptr).get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        field!(this, uses).write(_a0.with(|__s| __s.uses));
        field!(this, weak_uses).write(_a0.with(|__s| __s.weak_uses));
    }
}
impl Destructible for std___control_block {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    fn delete_object(this: Ptr<Self>) {
        Self::delete_virtual(this)
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Vec<i8>>,
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >(
            c"St15__pointer_blockINSt7__cxx1112basic_stringIcSt11char_traitsIcESaIcEEEE"
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>() { return Some(Box::new(__p.clone())); }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::dispose(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))), )
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(
        this: LvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block>
    for std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn upcast(
        __p: Ptr<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl
    Downcast<
        std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    > for std___control_block
{
    fn downcast(
        __p: Ptr<std___control_block>,
    ) -> Ptr<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        (__p).map_non_null(|__p| __p.derived_ptr::<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base)))
    }
}
impl Polymorphic
    for std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn dynamic_cast<__D: 'static>(
        __p: Ptr<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn delete_virtual(
        __p: Ptr<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy_virtual(
        this: LvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Vec<i8>>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___ >>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_std_basic_string_char__std_char_traits_char___std_allocator_char___::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_std_array_int__2__ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<Box<[i32]>>,
}
impl std___pointer_block_std_array_int__2__ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_array_int__2__>(
            c"St15__pointer_blockISt5arrayIiLm2EEE",
        ),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_array_int__2__>(
                offset_of_field!(std___pointer_block_std_array_int__2__, __base),
            );
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_std_array_int__2__>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_array_int__2__>(
                offset_of_field!(std___pointer_block_std_array_int__2__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_std_array_int__2__>(
                offset_of_field!(std___pointer_block_std_array_int__2__, __base),
            );
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_std_array_int__2__::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_std_array_int__2__>(
                    offset_of_field!(std___pointer_block_std_array_int__2__, __base),
                ),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_std_array_int__2__>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_std_array_int__2__ {
    fn upcast(__p: Ptr<std___pointer_block_std_array_int__2__>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_std_array_int__2__> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_std_array_int__2__> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_std_array_int__2__>(offset_of_field!(
                std___pointer_block_std_array_int__2__,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_std_array_int__2__ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_std_array_int__2__>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_std_array_int__2__ {
    fn delete_virtual(__p: Ptr<std___pointer_block_std_array_int__2__>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_array_int__2__ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_std_array_int__2__>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_array_int__2__ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<Box<[i32]>>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.pointer_.clone()).delete();
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___pointer_block_std_array_int__2__>>,
    ) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_std_array_int__2__>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___pointer_block_std_array_int__2__::__VTABLE_0,
        ));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std___pointer_block_P_ {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: std___control_block,
    #[offset(24)]
    #[byte_size(8)]
    pointer_: Ptr<P>,
}
impl std___pointer_block_P_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_P_>(c"St15__pointer_blockI1PE"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<std___pointer_block_P_>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<std___control_block>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| {
            std___pointer_block_P_::dispose(LvalueRef::bind(
                (__this.as_pointer()).derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                    std___pointer_block_P_,
                    __base
                )),
            ))
        },
        deleter: |__this, __a0| {
            std___control_block::deleter(LvalueRef::bind(__this.as_pointer()), __a0)
        },
    };
    pub fn dispose_virtual(this: LvalueRef<std___pointer_block_P_>) {
        std___control_block::dispose_virtual(LvalueRef::bind(
            (this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<std___control_block> for std___pointer_block_P_ {
    fn upcast(__p: Ptr<std___pointer_block_P_>) -> Ptr<std___control_block> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___pointer_block_P_> for std___control_block {
    fn downcast(__p: Ptr<std___control_block>) -> Ptr<std___pointer_block_P_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___pointer_block_P_>(offset_of_field!(
                std___pointer_block_P_,
                __base
            ))
        })
    }
}
impl Polymorphic for std___pointer_block_P_ {
    fn dynamic_cast<__D: 'static>(__p: Ptr<std___pointer_block_P_>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl std___pointer_block_P_ {
    fn delete_virtual(__p: Ptr<std___pointer_block_P_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    fn destroy_virtual(this: LvalueRef<std___pointer_block_P_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_P_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<P>) {
        std___control_block::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write((p).clone());
    }
    pub fn dispose(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.pointer_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std___pointer_block_P_>>) {
        let _a0 = _a0.const_cast();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write(_a0.with(|__s| __s.pointer_.clone()));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___pointer_block_P_>) {
        let _a0 = _a0.as_pointer();
        std___control_block::constructor_3(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&std___pointer_block_P_::__VTABLE_0));
        field!(this, pointer_).write({ (*_a0.upgrade().deref()).pointer_.clone() });
    }
}
impl std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_shared_ptr_std_array_int__2__ {}
impl std_shared_ptr_P_ {}
pub fn make_shared_27(
    __return: Ptr<
        std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___,
    >,
    args: LvalueRef<Vec<i8>>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<Vec<i8>> = Ptr::alloc((*args.upgrade().deref()).clone());
    std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_3_1(__return.clone(), (p ).clone() ) ;
    return;
}
pub fn make_shared_28(
    __return: Ptr<std_shared_ptr_std_array_int__2__>,
    args: LvalueRef<Box<[i32]>>,
) {
    let args = args.as_pointer();
    let mut p: Ptr<Box<[i32]>> = {
        let __p = Ptr::alloc(<Box<[i32]> as ZeroInitialization>::zero_init());
        {
            (__p.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (__p.clone()).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((args.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
        __p
    };
    std_shared_ptr_std_array_int__2__::constructor_3_1(__return.clone(), (p).clone());
    return;
}
pub fn make_shared_29(__return: Ptr<std_shared_ptr_P_>, args: LvalueRef<P>) {
    let args = args.as_pointer();
    let mut p: Ptr<P> = Ptr::alloc((*args.upgrade().deref()).clone());
    std_shared_ptr_P_::constructor_3_1(__return.clone(), (p).clone());
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_nullopt_t {}
impl std_nullopt_t {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {}
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<Vec<i8>>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((*value.upgrade().deref()).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Vec<i8>>,
}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn operator_assign_16_class_std_basic_string_char__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<Vec<i8>>,
    ) -> LvalueRef<std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___>
    {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            {
                this.with(|__s| __s.value_.clone())
                    .write(({ (*value.upgrade().deref()).clone() }));
            };
        } else {
            field!(this, value_).write({ Ptr::alloc((*value.upgrade().deref()).clone()) });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std_optional_std_array_int__2__ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<Box<[i32]>>) {
        let value = value.as_pointer();
        field!(this, value_).write({
            let __p = Ptr::alloc(<Box<[i32]> as ZeroInitialization>::zero_init());
            {
                (__p.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                let __p: Ptr<i32> = (__p.clone()).decay();
                for __i in 0..2 {
                    Constructor::construct(
                        __p.offset(__i),
                        ((value.decay()).offset(__i).bind_lvalue_const(),),
                    );
                }
            };
            __p
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_std_array_int__2__ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<Box<[i32]>>,
}
impl std_optional_std_array_int__2__ {
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<Box<[i32]>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn operator_assign_16_struct_std_array_int__2__ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<Box<[i32]>>,
    ) -> LvalueRef<std_optional_std_array_int__2__> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            {
                for __i in 0..2 {
                    assign!(
                        *(this.with(|__s| __s.value_.clone())).decay().offset(__i) =
                            *(value.decay()).offset(__i)
                    );
                }
                (this.with(|__s| __s.value_.clone()))
            };
        } else {
            field!(this, value_).write({
                let __p = Ptr::alloc(<Box<[i32]> as ZeroInitialization>::zero_init());
                {
                    (__p.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<i32> = (__p.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((value.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                };
                __p
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_optional_std_array_int__2__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        this.with(|__s| __s.value_.clone()).delete();
    }
}
impl std_optional_P_ {
    pub fn constructor_6_1(this: Ptr<Self>, value: LvalueRef<P>) {
        let value = value.as_pointer();
        field!(this, value_).write(Ptr::alloc((*value.upgrade().deref()).clone()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_optional_P_ {
    #[offset(0)]
    #[byte_size(8)]
    value_: Ptr<P>,
}
impl std_optional_P_ {
    pub fn operator_deref_26(this: LvalueRef<Self>) -> LvalueRef<P> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.value_.clone()));
    }
    pub fn operator_assign_16_struct_P_ref_0(
        this: LvalueRef<Self>,
        value: LvalueRef<P>,
    ) -> LvalueRef<std_optional_P_> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        if !((this.with(|__s| __s.value_.clone())).is_null()) {
            assign!(*this.with(|__s| __s.value_.clone()) = value);
        } else {
            field!(this, value_).write({ Ptr::alloc((*value.upgrade().deref()).clone()) });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for std_optional_P_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = this.with(|__s| __s.value_.clone());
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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_cpp2rust_optional_unusable {}
impl std_cpp2rust_optional_unusable {}
impl std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
impl std_optional_std_array_int__2__ {}
impl std_optional_P_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl P {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.x) } < { o.with(|__s| __s.x) });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0_i32);
        field!(this, s).write(vec![0]);
    }
}
pub fn copies_30(a: ParameterObject<Vec<i8>>, b: ParameterObject<Vec<i8>>) -> i32 {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(l, (std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |l| { temporary!(__tmp_16: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_15: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_17: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(l.clone(), ParameterObject::bind(temporary!(__tmp_15 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_16 = Rc::new(RefCell::new(Box::<[_]>::from( [ (((*a.upgrade().deref()) ) ).clone() , (((*b.upgrade().deref()) ) ).clone() , ] ) ))).decay() ), 2) )))) , LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    object!(v, (CxxVector<Vec<i8>>), |v| {
        CxxVector::construct_range((v.clone()), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object(), ())
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators((v .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object()) ;
    CxxVector::assign_iterators((v .as_pointer() ).bind_lvalue(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::rbegin_25 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::rend_28 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object()) ;
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators((v .as_pointer() ).bind_lvalue(), (temporary!(__tmp_18, Constructor::construct((__tmp_18.as_pointer()), ((temporary!(__tmp_19, {let __n: Value<isize> = Rc::new(RefCell::new((1_isize ))); Addition::addition((__tmp_19.as_pointer()), (temporary!(__tmp_20 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object(), ((Rc::new(RefCell::new(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ))).as_pointer()).bind_parameter_object())
    };
    let r: Ptr<Vec<i8>> = ({ (*v.borrow()).element((0_usize)) });
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((r).clone()).bind_lvalue_const(),
    );
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<Vec<i8>>>::bind((r).clone()),),
    );
    let c: Ptr<Vec<i8>> = (r).clone();
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<Vec<i8>>>>::bind((c).clone()),),
    );
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<RvalueRef<Vec<i8>>>::bind((r).clone()),),
    );
    {
        temporary!(__tmp_21: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_21,
                Constructor::construct(
                    (__tmp_21.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((b).clone()).bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_22: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_22,
                Constructor::construct(
                    (__tmp_22.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            ((a).clone()).bind_lvalue_const(),
        )
    };
    object!(d, (std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ), |d| { temporary!(__tmp_23: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_24: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_25: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5_1(d.clone(), ParameterObject::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(((*v.borrow()) ).begin() )))) , ParameterObject::bind(temporary!(__tmp_24 = Rc::new(RefCell::new(((*v.borrow()) ).end() )))) , LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    let p: Value<(Value<Vec<i8>>, Value<Vec<i8>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                ((*(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                ((*(( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::back_38 ( LvalueRef::bind(l .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ).clone()
            }),
        )),
    )));
    let _dtor_p = DestroyGuard::new(&p);
    object!(o, std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_6_1(LvalueRef::bind({ ((*p.borrow()) ).0 .as_pointer()  })));
    std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_assign_16_class_std_basic_string_char__ref_0 ( LvalueRef::bind(o .as_pointer() ) , LvalueRef ::bind ( { ((*p.borrow()) ).1 .as_pointer()  } ) , ) ;
    object!(
        t,
        (std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_),
        |t| {
            temporary!(__tmp_26: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(t.clone(), LvalueRef::bind((( { std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref_26 ( LvalueRef::bind(o .as_pointer() ) , ) } ) ).as_pointer() ), RvalueRef::bind(temporary!(__tmp_26 = Rc::new(RefCell::new(1 ))) ))
        }
    );
    object!(mut w, (CxxVector<(Value<Vec<i8>>, Value<i32>)>), |w| {
        CxxVector::construct((w), ())
    });
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<Vec<i8>>>::bind((a).clone()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ),
    );
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<Vec<i8>>>::bind(({ get_9(LvalueRef::bind(t.as_pointer())) }).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    object!(
        sp,
        (std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___),
        |sp| ({ make_shared_27(sp.clone(), LvalueRef::bind((a).clone()),) })
    );
    let arr : Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new(Box::<[_]>::from( [ (((*a.upgrade().deref()) ) ).clone() , (((*(( { std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_deref ( LvalueRef::bind(sp .as_pointer() ) , ) } ) ).as_pointer().upgrade().deref()) ) ).clone() , ] ) )) ;
    let _dtor_arr = DestroyGuard::new(&arr);
    swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    return ( ( ( ( ((*v.borrow()) ).size() ) . wrapping_add ( ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(d .as_pointer() ) , ) } ) ) ) . wrapping_add ( (w ).size() ) ) as i32 ) ;
}
pub fn copies_31(a: ParameterObject<Box<[i32]>>, b: ParameterObject<Box<[i32]>>) -> i32 {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(
        l,
        (std_list_std_array_int__2___std_allocator_std_array_int__2___),
        |l| {
            temporary!(__tmp_28: Value<Box<[ Box<[i32]> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_27: Value<CxxInitializerList<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_29: Value<CxxAllocator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_list_std_array_int__2___std_allocator_std_array_int__2___::constructor_6(
                l.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_28, {
                            {
                                (__tmp_28.as_pointer().decay().offset(0)).write(
                                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                                );
                                let __p: Ptr<i32> =
                                    (__tmp_28.as_pointer().decay().offset(0)).decay();
                                for __i in 0..2 {
                                    Constructor::construct(
                                        __p.offset(__i),
                                        ((a.decay()).offset(__i).bind_lvalue_const(),),
                                    );
                                }
                            };
                            {
                                (__tmp_28.as_pointer().decay().offset(1)).write(
                                    (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
                                );
                                let __p: Ptr<i32> =
                                    (__tmp_28.as_pointer().decay().offset(1)).decay();
                                for __i in 0..2 {
                                    Constructor::construct(
                                        __p.offset(__i),
                                        ((b.decay()).offset(__i).bind_lvalue_const(),),
                                    );
                                }
                            };
                        })
                        .decay()),
                        2
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_29 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    object!(v, (CxxVector<Box<[i32]>>), |v| CxxVector::construct_range(
        (v.clone()),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
                    LvalueRef::bind(l.as_pointer()),
                )
            })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
                    LvalueRef::bind(l.as_pointer()),
                )
            })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
                    LvalueRef::bind(l.as_pointer()),
                )
            }),
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
                    LvalueRef::bind(l.as_pointer()),
                )
            }),
        )))
        .as_pointer())
        .bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::rbegin_25(
                    LvalueRef::bind(l.as_pointer()),
                )
            }),
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({
                std_list_std_array_int__2___std_allocator_std_array_int__2___::rend_28(
                    LvalueRef::bind(l.as_pointer()),
                )
            }),
        )))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_30,
                Constructor::construct(
                    (__tmp_30.as_pointer()),
                    ((temporary!(__tmp_31, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_31.as_pointer()),
                            (temporary!(__tmp_32 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({
                    std_list_std_array_int__2___std_allocator_std_array_int__2___::begin_19(
                        LvalueRef::bind(l.as_pointer()),
                    )
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({
                    std_list_std_array_int__2___std_allocator_std_array_int__2___::end_22(
                        LvalueRef::bind(l.as_pointer()),
                    )
                }),
            )))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    let r: Ptr<Box<[i32]>> = ({ (*v.borrow()).element((0_usize)) });
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ({ (*r.upgrade().deref()).clone() }),
    );
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), {
        let __v: Value<Box<[i32]>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (__v.as_pointer()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (__v.as_pointer()).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((r.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    let c: Ptr<Box<[i32]>> = (r).clone();
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), {
        let __v: Value<Box<[i32]>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (__v.as_pointer()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (__v.as_pointer()).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((c.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    CxxVector::emplace_back((v.as_pointer()).bind_lvalue(), {
        let __v: Value<Box<[i32]>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        {
            (__v.as_pointer()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (__v.as_pointer()).decay();
            for __i in 0..2 {
                Constructor::construct(__p.offset(__i), ((r.decay()).offset(__i).bind_rvalue(),));
            }
        };
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_33,
                Constructor::construct(
                    (__tmp_33.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ (*b.upgrade().deref()).clone() }),
        )
    };
    {
        temporary!(__tmp_34: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_34,
                Constructor::construct(
                    (__tmp_34.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            ({ (*a.upgrade().deref()).clone() }),
        )
    };
    object!(
        d,
        (std_deque_std_array_int__2___std_allocator_std_array_int__2___),
        |d| {
            temporary!(__tmp_35: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_36: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_37: Value<CxxAllocator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::constructor_5_1(
                d.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_35 = Rc::new(RefCell::new((*v.borrow()).begin()))
                )),
                ParameterObject::bind(temporary!(
                    __tmp_36 = Rc::new(RefCell::new((*v.borrow()).end()))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_37 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    let p: Value<(Value<Box<[i32]>>, Value<Box<[i32]>>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new(
            ({
                (*({
                    std_list_std_array_int__2___std_allocator_std_array_int__2___::front_36(
                        LvalueRef::bind(l.as_pointer()),
                    )
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone()
            }),
        )),
        Rc::new(RefCell::new(
            ({
                (*({
                    std_list_std_array_int__2___std_allocator_std_array_int__2___::back_38(
                        LvalueRef::bind(l.as_pointer()),
                    )
                })
                .as_pointer()
                .upgrade()
                .deref())
                .clone()
            }),
        )),
    )));
    object!(
        o,
        std_optional_std_array_int__2__::constructor_6_1(LvalueRef::bind({
            (*p.borrow()).0.as_pointer()
        }))
    );
    std_optional_std_array_int__2__::operator_assign_16_struct_std_array_int__2__ref_0(
        LvalueRef::bind(o.as_pointer()),
        LvalueRef::bind({ (*p.borrow()).1.as_pointer() }),
    );
    object!(t, (std_tuple_std_array_int__2___int_), |t| {
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_std_array_int__2___int_::constructor_3_1(
            t.clone(),
            LvalueRef::bind(
                ({
                    std_optional_std_array_int__2__::operator_deref_26(LvalueRef::bind(
                        o.as_pointer(),
                    ))
                })
                .as_pointer(),
            ),
            RvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(1)))),
        )
    });
    object!(mut w, (CxxVector<(Value<Box<[i32]>>, Value<i32>)>), |w| {
        CxxVector::construct((w), ())
    });
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<Box<[i32]>>>::bind((a).clone()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ),
    );
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<Box<[i32]>>>::bind(
                ({ get_10(LvalueRef::bind(t.as_pointer())) }).as_pointer(),
            ),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    object!(sp, (std_shared_ptr_std_array_int__2__), |sp| ({
        make_shared_28(sp.clone(), LvalueRef::bind((a).clone()))
    }));
    let arr: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        {
            (arr.as_pointer().decay().offset(0))
                .write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
            let __p: Ptr<i32> = (arr.as_pointer().decay().offset(0)).decay();
            for __i in 0..2 {
                Constructor::construct(
                    __p.offset(__i),
                    ((a.decay()).offset(__i).bind_lvalue_const(),),
                );
            }
        };
        match (({
            std_shared_ptr_std_array_int__2__::operator_deref(LvalueRef::bind(sp.as_pointer()))
        })
        .as_pointer(),)
        {
            (__tmp_39,) => {
                (arr.as_pointer().decay().offset(1))
                    .write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                let __p: Ptr<i32> = (arr.as_pointer().decay().offset(1)).decay();
                for __i in 0..2 {
                    Constructor::construct(
                        __p.offset(__i),
                        ((__tmp_39.decay()).offset(__i).bind_lvalue_const(),),
                    );
                }
            }
        };
    };
    swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    return (((((*v.borrow()).size()).wrapping_add(
        ({
            std_deque_std_array_int__2___std_allocator_std_array_int__2___::size(LvalueRef::bind(
                d.as_pointer(),
            ))
        }),
    ))
    .wrapping_add((w).size())) as i32);
}
pub fn copies_32(a: ParameterObject<P>, b: ParameterObject<P>) -> i32 {
    let a = a.as_pointer();
    let b = b.as_pointer();
    object!(l, (std_list_P__std_allocator_P__), |l| {
        temporary!(__tmp_41: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_40: Value<CxxInitializerList<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<CxxAllocator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_P__std_allocator_P__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_40 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_41 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (*a.upgrade().deref()).clone(),
                            (*b.upgrade().deref()).clone(),
                        ])))
                    )
                    .decay()),
                    2
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_42 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(v, (CxxVector<P>), |v| CxxVector::construct_range(
        (v.clone()),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(l.as_pointer()),) })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::end_22(LvalueRef::bind(l.as_pointer()),) })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ()
    ));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), (64_usize));
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(l.as_pointer())) }),
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::end_22(LvalueRef::bind(l.as_pointer())) }),
        )))
        .as_pointer())
        .bind_parameter_object(),
    );
    CxxVector::assign_iterators(
        (v.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::rbegin_25(LvalueRef::bind(l.as_pointer())) }),
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({ std_list_P__std_allocator_P__::rend_28(LvalueRef::bind(l.as_pointer())) }),
        )))
        .as_pointer())
        .bind_parameter_object(),
    );
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_iterators(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_43,
                Constructor::construct(
                    (__tmp_43.as_pointer()),
                    ((temporary!(__tmp_44, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_44.as_pointer()),
                            (temporary!(__tmp_45 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({ std_list_P__std_allocator_P__::begin_19(LvalueRef::bind(l.as_pointer())) }),
            )))
            .as_pointer())
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(
                ({ std_list_P__std_allocator_P__::end_22(LvalueRef::bind(l.as_pointer())) }),
            )))
            .as_pointer())
            .bind_parameter_object(),
        )
    };
    let r: Ptr<P> = ({ (*v.borrow()).element((0_usize)) });
    CxxVector::push_back(
        (v.as_pointer()).bind_lvalue(),
        ((r).clone()).bind_lvalue_const(),
    );
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<P>>::bind((r).clone()),),
    );
    let c: Ptr<P> = (r).clone();
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<LvalueRef<Const<P>>>::bind((c).clone()),),
    );
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (<RvalueRef<P>>::bind((r).clone()),),
    );
    {
        temporary!(__tmp_46: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_46,
                Constructor::construct(
                    (__tmp_46.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ((b).clone()).bind_lvalue_const(),
        )
    };
    {
        temporary!(__tmp_47: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_47,
                Constructor::construct(
                    (__tmp_47.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            ((a).clone()).bind_lvalue_const(),
        )
    };
    object!(d, (std_deque_P__std_allocator_P__), |d| {
        temporary!(__tmp_48: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<CxxAllocator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_deque_P__std_allocator_P__::constructor_5_1(
            d.clone(),
            ParameterObject::bind(temporary!(
                __tmp_48 = Rc::new(RefCell::new((*v.borrow()).begin()))
            )),
            ParameterObject::bind(temporary!(
                __tmp_49 = Rc::new(RefCell::new((*v.borrow()).end()))
            )),
            LvalueRef::bind(temporary!(
                __tmp_50 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(p, ((Value<P>, Value<P>)), |p| ({
        pair_construct_33(
            p.clone(),
            LvalueRef::bind(
                ({ std_list_P__std_allocator_P__::front_36(LvalueRef::bind(l.as_pointer())) })
                    .as_pointer(),
            ),
            LvalueRef::bind(
                ({ std_list_P__std_allocator_P__::back_38(LvalueRef::bind(l.as_pointer())) })
                    .as_pointer(),
            ),
        )
    }));
    object!(
        o,
        std_optional_P_::constructor_6_1(LvalueRef::bind({ (*p.borrow()).0.as_pointer() }))
    );
    std_optional_P_::operator_assign_16_struct_P_ref_0(
        LvalueRef::bind(o.as_pointer()),
        LvalueRef::bind({ (*p.borrow()).1.as_pointer() }),
    );
    object!(t, (std_tuple_P__int_), |t| {
        temporary!(__tmp_51: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_tuple_P__int_::constructor_3_1(
            t.clone(),
            LvalueRef::bind(
                ({ std_optional_P_::operator_deref_26(LvalueRef::bind(o.as_pointer())) })
                    .as_pointer(),
            ),
            RvalueRef::bind(temporary!(__tmp_51 = Rc::new(RefCell::new(1)))),
        )
    });
    object!(mut w, (CxxVector<(Value<P>, Value<i32>)>), |w| {
        CxxVector::construct((w), ())
    });
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<P>>::bind((a).clone()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ),
    );
    CxxVector::emplace_back(
        (&mut w),
        (
            <LvalueRef<P>>::bind(({ get_11(LvalueRef::bind(t.as_pointer())) }).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    object!(sp, (std_shared_ptr_P_), |sp| ({
        make_shared_29(sp.clone(), LvalueRef::bind((a).clone()))
    }));
    let arr: Value<Box<[P]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        (*a.upgrade().deref()).clone(),
        (*({ std_shared_ptr_P_::operator_deref(LvalueRef::bind(sp.as_pointer())) })
            .as_pointer()
            .upgrade()
            .deref())
        .clone(),
    ])));
    let _dtor_arr = DestroyGuard::new(&arr);
    swap(
        (arr.decay().offset(0)).bind_lvalue(),
        (arr.decay().offset(1)).bind_lvalue(),
    );
    return (((((*v.borrow()).size())
        .wrapping_add(({ std_deque_P__std_allocator_P__::size(LvalueRef::bind(d.as_pointer())) })))
    .wrapping_add((w).size())) as i32);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<Box<[i32]> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_54 = {
                            ({
                                temporary!(
                                    __tmp_55 = Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                );
                                temporary!(
                                    __tmp_56 = Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                );
                                copies_30(
                                    ParameterObject::bind(__tmp_55.as_pointer()),
                                    ParameterObject::bind(__tmp_56.as_pointer()),
                                )
                            })
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_54)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_58 = Rc::new(RefCell::new(Box::<[i32]>::from(([1, 2,]))))
                            );
                            temporary!(
                                __tmp_59 = Rc::new(RefCell::new(Box::<[i32]>::from(
                                    std::array::from_fn::<_, 2, _>(|_| { 0_i32 })
                                )))
                            );
                            copies_31(
                                ParameterObject::bind(__tmp_58.as_pointer()),
                                ParameterObject::bind(__tmp_59.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_53, mut __tmp_57) => {
                        __tmp_53.with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                        (__tmp_53).clone()
                    }
                },
                {
                    ({
                        temporary!(
                            __tmp_61 = Rc::new(RefCell::new(P {
                                x: 1,
                                s: {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"p")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            }))
                        );
                        temporary!(
                            __tmp_62 = Rc::new(RefCell::new(P {
                                x: 2,
                                s: {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            }))
                        );
                        copies_32(
                            ParameterObject::bind(__tmp_61.as_pointer()),
                            ParameterObject::bind(__tmp_62.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_52, mut __tmp_60) => {
                    __tmp_52.with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn pair_construct_33(
    __return: Ptr<(Value<P>, Value<P>)>,
    first: LvalueRef<P>,
    second: LvalueRef<P>,
) {
    let first = first.as_pointer();
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer()))
            .write((*first.upgrade().deref()).clone());
        ((__return.clone()).with(|__p| __p.1.as_pointer()))
            .write((*second.upgrade().deref()).clone());
    };
    return;
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (LvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (LvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (LvalueRef<Const<Vec<i8>>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (LvalueRef<Const<Vec<i8>>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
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
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
        (LvalueRef<Vec<i8>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<Vec<i8>>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
        p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        __args: (LvalueRef<Vec<i8>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Vec<i8>>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(({ (*args_2.upgrade().deref()).clone() }))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Box<[i32]>>, Value<i32>)>,
        (LvalueRef<Box<[i32]>>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<Box<[i32]>>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Box<[i32]>>, Value<i32>)>>,
        p: Ptr<(Value<Box<[i32]>>, Value<i32>)>,
        __args: (LvalueRef<Box<[i32]>>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<Box<[i32]>>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(({ (*args_2.upgrade().deref()).clone() }))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
impl AssignableFrom<LvalueRef<Self>> for P {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Self>,), OrphanRuleMarker> for P {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (LvalueRef<Const<Self>>,), OrphanRuleMarker>
    for P
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<Const<Self>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.const_cast();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write({ (*args.upgrade().deref()).clone() });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<Self>,), OrphanRuleMarker> for P {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<Self>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            P::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<P>, Value<i32>)>,
        (LvalueRef<P>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (Value<P>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<P>, Value<i32>)>>,
        p: Ptr<(Value<P>, Value<i32>)>,
        __args: (LvalueRef<P>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<P>, Value<i32>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new(({ (*args_2.upgrade().deref()).clone() }))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Swappable for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type IndirectionResult = LvalueRef<Vec<i8> >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<i8> > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type IndirectionResult = LvalueRef<Vec<i8> >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Vec<i8> > { let a = a.const_cast(); LvalueRef ::bind ( (( { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (( { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) } ) ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write ( ( { Self :: operator_post_inc_9 ( LvalueRef::bind((a ).clone()) , 0 , ) } ) ) ;
} }
impl Swappable for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    type IndirectionResult = LvalueRef<Box<[i32]>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Box<[i32]>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type IndirectionResult = LvalueRef<Box<[i32]>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Box<[i32]>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_9(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_list_iterator_P__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_P__false_ {
    type IndirectionResult = LvalueRef<P>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_P__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_P__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type IndirectionResult = LvalueRef<P>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<P> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_9(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! ( ( { operator_eq_1 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ( { operator_eq_0 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! ( ( { operator_eq_0 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_std_array_int__2___false_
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
    for std___cpp2rust_list_iterator_std_array_int__2___false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_eq_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_P__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_P__false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_eq_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_list_iterator_P__false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_5(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_eq_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_4(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_std_array_int__2___false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_std_array_int__2___false__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_P__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_P__false__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_deque_P__std_allocator_P__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_P__std_allocator_P__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_P__std_allocator_P__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_P__std_allocator_P__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_array_int__2___std_allocator_std_array_int__2___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_std_array_int__2___std_allocator_std_array_int__2___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_array_int__2___std_allocator_std_array_int__2___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_list_P__std_allocator_P__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_P__std_allocator_P__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_P__std_allocator_P__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_P__std_allocator_P__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_array_int__2___std_allocator_std_array_int__2___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_list_std_array_int__2___std_allocator_std_array_int__2___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_list_std_array_int__2___std_allocator_std_array_int__2___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_optional_P_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_P_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_optional_std_array_int__2__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_array_int__2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_optional_std_array_int__2__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_optional_std_array_int__2__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_optional_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_P_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_P_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_P_::move_assign is never defined")
    }
}
impl CopyAssignable for std_shared_ptr_std_array_int__2__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_array_int__2__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_shared_ptr_std_array_int__2__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_shared_ptr_std_array_int__2__::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_basic_string_char__std_char_traits_char___std_allocator_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_tuple_P__int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_P__int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_P__int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_P__int_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_array_int__2___int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_array_int__2___int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_std_array_int__2___int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_std_array_int__2___int_::move_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
