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
pub struct std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____
{
    #[offset(0)]
    #[byte_size(8)]
    base_: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
}
impl std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ { pub  fn constructor_2(this: Ptr<Self>, mut base: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ , ) { field!(this, base_).write((base ).clone() ); } pub fn base ( this: LvalueRef<Const<Self>> , ) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ { let this = this.const_cast(); return field!(this , base_).cloned() ;
} pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<f32 > { let this = this.const_cast(); let position : Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(field!(this , base_).cloned() )) ;
;
;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(position .as_pointer() ) , ) ;
return LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(position .as_pointer() , __base) ) , ) }   ).as_pointer() ) ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ > { let this = this.as_pointer(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ > { let this = this.as_pointer(); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(field_ptr!(this , base_) ) , ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ { type DifferenceType = isize ; type ValueType = f32 ; type Pointer = Ptr< f32 > ; type Reference = LvalueRef<f32 >; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
    b: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_1: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(  match temporary!(__tmp_1 = Rc::new(RefCell::new(  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind((a ).clone()) , ) }   ))) { __tmp_0 => field_ptr!(__tmp_0, __base) }   ) , LvalueRef ::bind (   match temporary!(__tmp_3 = Rc::new(RefCell::new(  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind((b ).clone()) , ) }   ))) { __tmp_2 => field_ptr!(__tmp_2, __base) }   ) , )
        }
    };
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
    b: LvalueRef<Const<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_5: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(  match temporary!(__tmp_5 = Rc::new(RefCell::new(  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind((a ).clone()) , ) }   ))) { __tmp_4 => field_ptr!(__tmp_4, __base) }   ) , LvalueRef ::bind (   match temporary!(__tmp_7 = Rc::new(RefCell::new(  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::base ( LvalueRef::bind((b ).clone()) , ) }   ))) { __tmp_6 => field_ptr!(__tmp_6, __base) }   ) , )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    #[offset(0)]
    #[byte_size(8)]
    i_: RandomAccessIterator<f32>,
}
impl Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, i_).write(RandomAccessIterator::default());
    }
    pub fn constructor_2(this: Ptr<Self>, i: ParameterObject<RandomAccessIterator<f32>>) {
        let i = i.as_pointer();
        Constructor::construct(field_ptr!(this, i_), (((i).clone()).bind_lvalue_const(),));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<f32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (Indirection::indirection((field_ptr!(this, i_)).bind_lvalue_const())).as_pointer(),
        );
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ >>,
    ) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return Cpp17EqualityComparable::is_equal(
            (field_ptr!(this, i_)).bind_lvalue_const(),
            (field_ptr!(o, i_)).bind_lvalue_const(),
        );
    }
    pub fn operator_ne(
        this: LvalueRef<Const<Self>>,
        o: LvalueRef<Const<Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ >>,
    ) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return NotEqualComparable::is_not_equal(
            (field_ptr!(this, i_)).bind_lvalue_const(),
            (field_ptr!(o, i_)).bind_lvalue_const(),
        );
    }
}
impl IteratorTraits
    for Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type DifferenceType = isize;
    type ValueType = f32;
    type Pointer = Ptr<f32>;
    type Reference = LvalueRef<f32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base:
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
}
impl Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    pub fn constructor_1(this: Ptr<Self>) {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_1(field_ptr!(this, __base)) ;
    }
    pub fn constructor_2(this: Ptr<Self>, i: ParameterObject<RandomAccessIterator<f32>>) {
        let i = i.as_pointer();
        {
            temporary!(__tmp_8: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(field_ptr!(this, __base), ParameterObject::bind(temporary!(__tmp_8, Constructor::construct( __tmp_8.as_pointer() , (((i ).clone()).bind_lvalue_const(),)) )) )
        };
    }
    pub fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > {
        let this = this.as_pointer();
        PrefixIncrement::prefix_increment((field_ptr!(field_ptr!(this, __base), i_)).bind_lvalue())
            .as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_dec_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(field_ptr!(this, __base), i_)).bind_lvalue())
            .as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
        let this = this.as_pointer();
        let mut r : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = (  * this .upgrade().deref()   ).clone() ;
        {
            let __v: Value<RandomAccessIterator<f32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            PostfixIncrement::postfix_increment(
                __v.as_pointer(),
                (field_ptr!(field_ptr!(this, __base), i_)).bind_lvalue(),
            );
        };
        return r;
    }
}
impl IteratorTraits
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type DifferenceType = isize;
    type ValueType = f32;
    type Pointer = Ptr<f32>;
    type Reference = LvalueRef<f32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<f32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                3_f32, 1_f32, 2_f32, 5_f32, 4_f32,
            ]))))
            .decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut r, CxxVector<f32>, |r| CxxVector::construct(
        r,
        (3_usize,)
    ));
    object!(
        e,
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
        |e| {
            temporary!(__tmp_14: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            if {
                temporary!(__tmp_10: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_11: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_12: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_13: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_9: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Cpp17EqualityComparable::is_equal((temporary!(__tmp_9,   { let _first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_10 = Rc::new(RefCell::new((v ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ; let _last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____  = { let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_11 = Rc::new(RefCell::new((v ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ; temporary!(__tmp_12 = Rc::new(RefCell::new((r ).begin() ))); temporary!(__tmp_13 = Rc::new(RefCell::new((r ).end() ))); partial_sort_copy_2 ( __tmp_9.as_pointer() , _first , _last , ParameterObject::bind(__tmp_12.as_pointer()) , ParameterObject::bind(__tmp_13.as_pointer()) , ) }   )).bind_lvalue_const(), ((Rc::new(RefCell::new((r ).end() ))).as_pointer()).bind_lvalue_const())
            } {
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(e.clone(), ParameterObject::bind(temporary!(__tmp_14 = Rc::new(RefCell::new((v ).end() )))) ) ;
            } else {
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_1(e.clone()) ;
            }
        }
    );
    printf!(
        b"%g %g %g\n",
        ((r).element(0_usize).read()) as f64,
        ((r).element(1_usize).read()) as f64,
        ((r).element(2_usize).read()) as f64
    );
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            reverse_3(
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_15 = Rc::new(RefCell::new((v ).begin() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                { (*e.borrow()).clone() },
            )
        }
    };
    printf!(b"%g\n", ((v).element(0_usize).read()) as f64);
    {
        temporary!(__tmp_17: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_16, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Addition::addition(
                    __tmp_16.as_pointer(),
                    (temporary!(__tmp_17 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            }))
            .bind_parameter_object();
            let __last =
                (temporary!(__tmp_18 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<f32> {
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
    {
        temporary!(__tmp_19: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            inplace_merge_4(
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_19 = Rc::new(RefCell::new((v ).begin() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_20, {let __n: Value<isize> = Rc::new(RefCell::new( 1_isize  )); Addition::addition( __tmp_20.as_pointer() , (temporary!(__tmp_21 = Rc::new(RefCell::new((v ).begin() )))).bind_lvalue_const(), __n.as_pointer().bind_lvalue_const())} )) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_22 = Rc::new(RefCell::new((v ).end() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            next_permutation_5(
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_23 = Rc::new(RefCell::new((v ).begin() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_24 = Rc::new(RefCell::new((v ).end() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    let c: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = {
        temporary!(__tmp_25: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Rc::new(RefCell::new({
            copy_backward_6(
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_25 = Rc::new(RefCell::new((r ).begin() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_26 = Rc::new(RefCell::new((r ).end() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_27 = Rc::new(RefCell::new((v ).end() )))) ) ;
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }))
    };
    printf!( b"%g %g\n" ,   ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(c .as_pointer() , __base) ) , ) }   ).as_pointer().read()) as f64   ,   (  (v ).element( 4_usize  ) .read()  ) as f64   );
    object!(a,  std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  , |a| { temporary!(__tmp_28: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::constructor_2(a.clone(), { let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_28 = Rc::new(RefCell::new((v ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )  });
    object!(z,  std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____  , |z| { temporary!(__tmp_29: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____::constructor_2(z.clone(), { let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_29 = Rc::new(RefCell::new((v ).begin() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )  });
    {
        let i : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ > = Rc::new(RefCell::new(( *a.borrow()  ).clone() )) ;
        'loop_: while {
            operator_ne_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(z.as_pointer()),
            )
        } {
            'for_body: {
                printf!( b"%g " ,   ((  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) }   ).as_pointer().read()) as f64   );
            }
            std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        }
    }
    printf!(
        b"%d\n",
        ({
            operator_eq_0(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(z.as_pointer()),
            )
        }) as i32
    );
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<f32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_30 = Rc::new(RefCell::new((r).begin())));
                temporary!(__tmp_31 = Rc::new(RefCell::new((r).end())));
                partial_sort_copy_7(
                    __v.as_pointer(),
                    { (*a.borrow()).clone() },
                    { (*z.borrow()).clone() },
                    ParameterObject::bind(__tmp_30.as_pointer()),
                    ParameterObject::bind(__tmp_31.as_pointer()),
                )
            };
        }
    };
    {
        reverse_8({ (*a.borrow()).clone() }, { (*z.borrow()).clone() })
    };
    printf!(
        b"%g %g\n",
        ((r).element(0_usize).read()) as f64,
        ((v).element(0_usize).read()) as f64
    );
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_32 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_33 = Rc::new(RefCell::new((v).end())));
            stable_sort_9(
                ParameterObject::bind(__tmp_32.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%g\n" ,   ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(  match temporary!(__tmp_35 = Rc::new(RefCell::new(  { prev_10 ( { let __v: Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_36 = Rc::new(RefCell::new((v ).end() )))) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , 1_isize , ) }   ))) { __tmp_34 => field_ptr!(__tmp_34, __base) }   ) , ) }   ).as_pointer().read()) as f64   )
    };
    0
}
pub fn advance_by_11(
    it: LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    >,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind((it ).clone()) , ) ;
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind((it ).clone()) , ) ;
        }
        n.prefix_inc();
    }
}
pub fn advance_12(
    it: LvalueRef<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    >,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_11(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_13(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        'for_body: {
            n.prefix_inc();
        }
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    return n;
}
pub fn distance_14(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> isize {
    return { distance_between_13(first, last, InputIteratorTag) };
}
pub fn prev_10(
    it: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut n: isize,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    let it: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(it));
    {
        advance_12(LvalueRef::bind(it.as_pointer()), -n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn copy_backward_6(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    out: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    let out: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(out));
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        let __rhs =  (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!((  { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(last .as_pointer() ) , ) }   ).as_pointer() , __base) ) , ) }   ).as_pointer().read()  ;
        (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!((  { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() , __base) ) , ) }   ).as_pointer() .write( __rhs ) ;
    }
    return (*out.borrow()).clone();
}
pub fn iter_swap_15(
    a: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    b: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    let a: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(a));
    let b: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(b));
    swap(((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(a .as_pointer() , __base) ) , ) }   ).as_pointer() ).bind_lvalue(), ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(b .as_pointer() , __base) ) , ) }   ).as_pointer() ).bind_lvalue()) ;
}
pub fn iter_swap_16(
    a : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    b : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
) {
    let a : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(a)) ;
    let b : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(b)) ;
    swap(((  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(a .as_pointer() ) , ) }   ).as_pointer() ).bind_lvalue(), ((  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(b .as_pointer() ) , ) }   ).as_pointer() ).bind_lvalue()) ;
}
pub fn reverse_3(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(last .as_pointer() ) , ) ;
        if {
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
        } {
            return;
        }
        ({ iter_swap_15({ (*first.borrow()).clone() }, { (*last.borrow()).clone() }) });
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
}
pub fn reverse_8(
    first : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    last : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
) {
    let first : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(last)) ;
    'loop_: while {
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_dec_10 ( LvalueRef::bind(last .as_pointer() ) , ) ;
        if {
            operator_eq_0(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        ({ iter_swap_16({ (*first.borrow()).clone() }, { (*last.borrow()).clone() }) });
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
}
pub fn rotate_17(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    middle: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ {
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let middle: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(middle));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    if {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(middle .as_pointer() , __base) ) , )
    } {
        return (*last.borrow()).clone();
    }
    if {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(middle .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        return (*first.borrow()).clone();
    }
    let write: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new((*first.borrow()).clone()));
    let next_read: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new((*first.borrow()).clone()));
    {
        let read: Value<
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
        > = Rc::new(RefCell::new((*middle.borrow()).clone()));
        'loop_: while {
            Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(read .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
        } {
            'for_body: {
                if {
                    Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(write .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(next_read .as_pointer() , __base) ) , )
                } {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                ({ iter_swap_15({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(write .as_pointer() ) , ) ;
            }
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(read .as_pointer() ) , ) ;
        }
    }
    let mut result : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ( *write.borrow()  ).clone() ;
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(write .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(next_read .as_pointer() , __base) ) , )
    } {
        let mut next_middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ = ( *next_read.borrow()  ).clone() ;
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let read : Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new((next_middle ).clone() )) ;
            'loop_: while {
                Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(read .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
            } {
                'for_body: {
                    if {
                        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(write .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(next_read .as_pointer() , __base) ) , )
                    } {
                        CopyAssignable::copy_assign(
                            (next_read.as_pointer()).bind_lvalue(),
                            (read.as_pointer()).bind_lvalue_const(),
                        )
                        .as_pointer();
                    }
                    ({ iter_swap_15({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(write .as_pointer() ) , ) ;
                }
                Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(read .as_pointer() ) , ) ;
            }
        }
    }
    return result;
}
pub fn merge_ranges_18(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    middle: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let comp = comp.as_pointer();
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let middle: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(middle));
    if (n1 == 0_i64) || (n2 == 0_i64) {
        return;
    }
    if (n1 + n2) == 2_i64 {
        if {
            cpp2rust_library_LessElements :: operator_call_1_float_float ( LvalueRef::bind((comp ).clone()) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(middle .as_pointer() , __base) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , ) }   ).as_pointer() ) , )
        } {
            {
                iter_swap_15({ (*first.borrow()).clone() }, {
                    (*middle.borrow()).clone()
                })
            };
        };
        return;
    }
    let cut1: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new((*first.borrow()).clone()));
    let cut2: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new((*middle.borrow()).clone()));
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if n1 > n2 {
        half1 = n1 / 2_i64;
        {
            advance_12(LvalueRef::bind(cut1.as_pointer()), half1)
        };
        {
            let mut n: i64 = n2;
            'loop_: while n > 0_i64 {
                let it : Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(( *cut2.borrow()  ).clone() )) ;
                {
                    advance_12(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if {
                    cpp2rust_library_LessElements :: operator_call_1_float_float ( LvalueRef::bind((comp ).clone()) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(it .as_pointer() , __base) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(cut1 .as_pointer() , __base) ) , ) }   ).as_pointer() ) , )
                } {
                    half2 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign((cut2 .as_pointer() ).bind_lvalue(), ((  { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(it .as_pointer() ) , ) }   ).as_pointer() ).bind_lvalue_const()).as_pointer() ;
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = n2 / 2_i64;
        {
            advance_12(LvalueRef::bind(cut2.as_pointer()), half2)
        };
        {
            let mut n: i64 = n1;
            'loop_: while n > 0_i64 {
                let it : Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(( *cut1.borrow()  ).clone() )) ;
                {
                    advance_12(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if !({
                    cpp2rust_library_LessElements :: operator_call_1_float_float ( LvalueRef::bind((comp ).clone()) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(cut2 .as_pointer() , __base) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(it .as_pointer() , __base) ) , ) }   ).as_pointer() ) , )
                }) {
                    half1 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign((cut1 .as_pointer() ).bind_lvalue(), ((  { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(it .as_pointer() ) , ) }   ).as_pointer() ).bind_lvalue_const()).as_pointer() ;
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    let mut next : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ =   { rotate_17 ( { ( *cut1.borrow()  ).clone()  } , { ( *middle.borrow()  ).clone()  } , { ( *cut2.borrow()  ).clone()  } , ) }   ;
    {
        merge_ranges_18(
            { (*first.borrow()).clone() },
            { (*cut1.borrow()).clone() },
            (next).clone(),
            half1,
            half2,
            LvalueRef::bind((comp).clone()),
        )
    };
    {
        merge_ranges_18(
            (next).clone(),
            { (*cut2.borrow()).clone() },
            (last).clone(),
            n1 - half1,
            n2 - half2,
            LvalueRef::bind((comp).clone()),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_LessElements {}
impl cpp2rust_library_LessElements {
    pub fn operator_call_1_float_float(
        this: LvalueRef<Self>,
        a: LvalueRef<f32>,
        b: LvalueRef<f32>,
    ) -> bool {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } < { b.read() };
    }
}
pub fn inplace_merge_4(
    mut first : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut middle : Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    mut last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) {
    let comp: Value<cpp2rust_library_LessElements> =
        Rc::new(RefCell::new(<cpp2rust_library_LessElements>::default()));
    {
        merge_ranges_18(
            (first).clone(),
            (middle).clone(),
            (last).clone(),
            ({ distance_14((first).clone(), (middle).clone()) }) as i64,
            ({ distance_14((middle).clone(), (last).clone()) }) as i64,
            LvalueRef::bind(comp.as_pointer()),
        )
    };
}
pub fn heap_rise_19(
    first: ParameterObject<RandomAccessIterator<f32>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<f32>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            ({
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
        } < { value.read() })
        {
            break;
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = parent;
    }
    {
        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
        Subscripting::subscripting(
            ((first).clone()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    }
    .write(value.read());
}
pub fn heap_adjust_20(
    first: ParameterObject<RandomAccessIterator<f32>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<f32>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if ({
            let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .read())
            < ({
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read())
        {
            child.prefix_dec();
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_37,
                Constructor::construct(
                    __tmp_37.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_19(
                ParameterObject::bind(__tmp_37.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn pop_heap_21(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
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
    if n > 1_isize {
        let value: Value<f32> = Rc::new(RefCell::new(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        ));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .read(),
        );
        {
            temporary!(__tmp_38: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_38,
                    Constructor::construct(
                        __tmp_38.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_20(
                    ParameterObject::bind(__tmp_38.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn make_heap_22(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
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
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            let value: Value<f32> = Rc::new(RefCell::new(
                {
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .read(),
            ));
            {
                temporary!(__tmp_39: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_39,
                        Constructor::construct(
                            __tmp_39.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_20(
                        ParameterObject::bind(__tmp_39.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn sort_heap_23(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_40: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_41: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_40,
                        Constructor::construct(
                            __tmp_40.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_41,
                        Constructor::construct(
                            __tmp_41.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_21(
                        ParameterObject::bind(__tmp_40.as_pointer()),
                        ParameterObject::bind(__tmp_41.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn stable_sort_9(
    first: ParameterObject<RandomAccessIterator<f32>>,
    last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_42: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_42,
                Constructor::construct(
                    __tmp_42.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_43,
                Constructor::construct(
                    __tmp_43.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<f32> {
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
}
pub fn partial_sort_copy_2(
    __return: Ptr<RandomAccessIterator<f32>>,
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    out: ParameterObject<RandomAccessIterator<f32>>,
    out_last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let out = out.as_pointer();
    let out_last = out_last.as_pointer();
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    object!(middle, RandomAccessIterator<f32>, |middle| {
        Constructor::construct(middle.clone(), (((out).clone()).bind_lvalue_const(),))
    });
    'loop_: while ({
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    }) && (NotEqualComparable::is_not_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out_last).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            let __rhs =  (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , ) }   ).as_pointer().read()  ;
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
        }
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    if Cpp17EqualityComparable::is_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_44,
                Constructor::construct(
                    __tmp_44.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_45,
                Constructor::construct(
                    __tmp_45.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_22(
                ParameterObject::bind(__tmp_44.as_pointer()),
                ParameterObject::bind(__tmp_45.as_pointer()),
            )
        }
    };
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        'for_body: {
            if   ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , ) }   ).as_pointer().read()) < ((Indirection::indirection(((out ).clone()).bind_lvalue_const())).as_pointer() .read())   { let value : Value<f32 > = Rc::new(RefCell::new( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , ) }   ).as_pointer().read()  )) ;
;
;
{ temporary!(__tmp_46: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_46, Constructor::construct( __tmp_46.as_pointer() , (((out ).clone()).bind_lvalue_const(),)) ); heap_adjust_20 ( ParameterObject::bind(__tmp_46.as_pointer()) ,   ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (middle .as_pointer() ).bind_lvalue_const(), (middle .as_pointer() ).bind_lvalue_const()); __r.as_pointer().read()} ) as i64   ,   ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (middle .as_pointer() ).bind_lvalue_const(), ((out ).clone()).bind_lvalue_const()); __r.as_pointer().read()} ) as i64   , LvalueRef ::bind ( value .as_pointer() ) , ) }   } ;
}
        }
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_inc_4 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    {
        temporary!(__tmp_47: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_47,
                Constructor::construct(
                    __tmp_47.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_48,
                Constructor::construct(
                    __tmp_48.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            sort_heap_23(
                ParameterObject::bind(__tmp_47.as_pointer()),
                ParameterObject::bind(__tmp_48.as_pointer()),
            )
        }
    };
    Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
    return;
}
pub fn partial_sort_copy_7(
    __return: Ptr<RandomAccessIterator<f32>>,
    first : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    last : std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____,
    out: ParameterObject<RandomAccessIterator<f32>>,
    out_last: ParameterObject<RandomAccessIterator<f32>>,
) {
    let out = out.as_pointer();
    let out_last = out_last.as_pointer();
    let first : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ >  = Rc::new(RefCell::new(last)) ;
    object!(middle, RandomAccessIterator<f32>, |middle| {
        Constructor::construct(middle.clone(), (((out).clone()).bind_lvalue_const(),))
    });
    'loop_: while ({
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (NotEqualComparable::is_not_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out_last).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            let __rhs =  (  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()  ;
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
        }
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    if Cpp17EqualityComparable::is_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_49,
                Constructor::construct(
                    __tmp_49.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_50,
                Constructor::construct(
                    __tmp_50.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_22(
                ParameterObject::bind(__tmp_49.as_pointer()),
                ParameterObject::bind(__tmp_50.as_pointer()),
            )
        }
    };
    'loop_: while {
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            if   ((  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()) < ((Indirection::indirection(((out ).clone()).bind_lvalue_const())).as_pointer() .read())   { let value : Value<f32 > = Rc::new(RefCell::new( (  { std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).as_pointer().read()  )) ;
;
;
{ temporary!(__tmp_51: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_51, Constructor::construct( __tmp_51.as_pointer() , (((out ).clone()).bind_lvalue_const(),)) ); heap_adjust_20 ( ParameterObject::bind(__tmp_51.as_pointer()) ,   ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (middle .as_pointer() ).bind_lvalue_const(), (middle .as_pointer() ).bind_lvalue_const()); __r.as_pointer().read()} ) as i64   ,   ( {let __r: Value<isize> = Rc::new(RefCell::new(0)); Subtraction::subtraction(__r.as_pointer(), (middle .as_pointer() ).bind_lvalue_const(), ((out ).clone()).bind_lvalue_const()); __r.as_pointer().read()} ) as i64   , LvalueRef ::bind ( value .as_pointer() ) , ) }   } ;
}
        }
        std_reverse_iterator_Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float_____ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    {
        temporary!(__tmp_52: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<f32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_52,
                Constructor::construct(
                    __tmp_52.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_53,
                Constructor::construct(
                    __tmp_53.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            sort_heap_23(
                ParameterObject::bind(__tmp_52.as_pointer()),
                ParameterObject::bind(__tmp_53.as_pointer()),
            )
        }
    };
    Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
    return;
}
pub fn next_permutation_5(
    first: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    last: Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
) -> bool {
    let first: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(first));
    let last: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new(last));
    if {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_eq ( LvalueRef::bind(field_ptr!(first .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(last .as_pointer() , __base) ) , )
    } {
        return false;
    }
    let i: Value<
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
    > = Rc::new(RefCell::new((*last.borrow()).clone()));
    Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(i .as_pointer() ) , ) ;
    'loop_: while {
        Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_ne ( LvalueRef::bind(field_ptr!(i .as_pointer() , __base) ) , LvalueRef ::bind ( field_ptr!(first .as_pointer() , __base) ) , )
    } {
        let next: Value<
            Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____,
        > = Rc::new(RefCell::new((*i.borrow()).clone()));
        Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        if   ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(i .as_pointer() , __base) ) , ) }   ).as_pointer().read()) < ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(next .as_pointer() , __base) ) , ) }   ).as_pointer().read())   { let j : Value<Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ > = Rc::new(RefCell::new(( *last.borrow()  ).clone() )) ;
;
;
Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(j .as_pointer() ) , ) ;
'loop_: while ! (     ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(i .as_pointer() , __base) ) , ) }   ).as_pointer().read()) < ((  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(j .as_pointer() , __base) ) , ) }   ).as_pointer().read())     ) { Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_dec_5 ( LvalueRef::bind(j .as_pointer() ) , ) ;
} ( { iter_swap_15 ( { ( *i.borrow()  ).clone()  } , { ( *j.borrow()  ).clone()  } , ) } ) ;
  { reverse_3 ( { ( *next.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , ) }   ;
return true ;
}
    }
    ({ reverse_3({ (*first.borrow()).clone() }, { (*last.borrow()).clone() }) });
    return false;
}
pub fn allocator_allocate_24(
    self_: LvalueRef<CxxAllocator<f32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_25(_a0: LvalueRef<Const<CxxAllocator<f32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f32>() as u64) as usize;
}
pub fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: Ptr<f32>,
    args: LvalueRef<Const<f32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_27(_a0: LvalueRef<CxxAllocator<f32>>, mut object: Ptr<f32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f32>();
        (__p.clone()).write(0_f32);
        __p
    };
}
pub fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<f32>>,
    mut object: Ptr<f32>,
    args: RvalueRef<f32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_29(_a0: LvalueRef<CxxAllocator<f32>>, mut object: Ptr<f32>) {
    let _a0 = _a0.as_pointer();
}
impl Swappable
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type IndirectionResult = LvalueRef<f32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<f32> {
        let a = a.const_cast();
        LvalueRef ::bind ( (  { Base___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____ :: operator_deref ( LvalueRef::bind(field_ptr!(a , __base) ) , ) }   ).as_pointer() )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_4(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_6(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for Bidi___gnu_cxx___normal_iterator_float_ptr__std_vector_float__std_allocator_float____
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
