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
impl std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ { pub  fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<Vec<i8>> >, ) { let container = container.as_pointer(); field!(this, container_).write((  container   ).clone() ); } pub fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field!(this , container_).cloned() ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<Vec<i8>>, |v| CxxVector::construct(
        v,
        (3_usize,)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_1 = Rc::new(RefCell::new((v).end())));
            fill_1(
                ParameterObject::bind(__tmp_0.as_pointer()),
                ParameterObject::bind(__tmp_1.as_pointer()),
                Ptr::<i8>::from_string_literal(b"ab"),
            )
        }
    };
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(&(*(v).element(2_usize).upgrade().deref())))
            });
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut d, CxxVector<f64>, |d| CxxVector::construct(
        d,
        (2_usize,)
    ));
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new((d).begin())));
            temporary!(__tmp_3 = Rc::new(RefCell::new((d).end())));
            temporary!(__tmp_4 = Rc::new(RefCell::new(1)));
            fill_2(
                ParameterObject::bind(__tmp_2.as_pointer()),
                ParameterObject::bind(__tmp_3.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }
    };
    {
        {
            let mut __tmp_5 = { (d).element(1_usize).read() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_7 = Rc::new(RefCell::new((v).end())));
            temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"ab")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            temporary!(
                __tmp_9 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            replace_3(
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_10 = Rc::new(RefCell::new((v).begin())));
                fill_n_4(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    1,
                    Ptr::<i8>::from_string_literal(b"z"),
                )
            };
        }
    };
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(&(*(v).element(0_usize).upgrade().deref())))
                });
                libcc2rs::cout()
            },
            { (*(v).element(1_usize).upgrade().deref()).clone() },
        ) {
            (__tmp_11, mut __tmp_12) => {
                __tmp_11.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_12)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(mut a, CxxVector<i32>, |a| CxxVector::construct(
        a,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut b, CxxVector<i64>, |b| CxxVector::construct(
        b,
        (3_usize,)
    ));
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i64>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_13 = Rc::new(RefCell::new((a).begin())));
                temporary!(__tmp_14 = Rc::new(RefCell::new((a).end())));
                temporary!(__tmp_15 = Rc::new(RefCell::new((b).begin())));
                copy_5(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_13.as_pointer()),
                    ParameterObject::bind(__tmp_14.as_pointer()),
                    ParameterObject::bind(__tmp_15.as_pointer()),
                )
            };
        }
    };
    object!(s, CxxVector<Vec<i8>>, |s| CxxVector::construct(
        s.clone(),
        ()
    ));
    let w: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(b"x"),
        Ptr::<i8>::from_string_literal(b"yy"),
    ])));
    {
        copy_6(w.decay(), w.decay().offset((2) as isize), {
            back_inserter_0(LvalueRef::bind(s.as_pointer()))
        })
    };
    CxxVector::assign_iterators(
        (s.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new(w.decay()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(w.decay().offset((2) as isize)))).as_pointer())
            .bind_parameter_object(),
    );
    {
        match (
            match (
                {
                    let mut __tmp_18 = { (b).element(2_usize).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                    libcc2rs::cout()
                },
                { (*({ (*s.borrow()).element(1_usize) }).upgrade().deref()).clone() },
            ) {
                (__tmp_17, mut __tmp_19) => {
                    __tmp_17.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_19)));
                    (__tmp_17).clone()
                }
            },
            { ((*s.borrow()).size()) as u64 },
        ) {
            (__tmp_16, mut __tmp_20) => {
                __tmp_16.with_mut(|__v: &mut Stream| __v.put(__tmp_20));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    match (
                        {
                            let mut __tmp_24 = {
                                {
                                    temporary!(
                                        __tmp_25 = Rc::new(RefCell::new((*s.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_26 = Rc::new(RefCell::new((*s.borrow()).end()))
                                    );
                                    binary_search_7(
                                        ParameterObject::bind(__tmp_25.as_pointer()),
                                        ParameterObject::bind(__tmp_26.as_pointer()),
                                        Ptr::<i8>::from_string_literal(b"x"),
                                    )
                                }
                            };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_24));
                            libcc2rs::cout()
                        },
                        {
                            (match (
                                temporary!(__tmp_29, {
                                    temporary!(
                                        __tmp_30 = Rc::new(RefCell::new((*s.borrow()).begin()))
                                    );
                                    temporary!(
                                        __tmp_31 = Rc::new(RefCell::new((*s.borrow()).end()))
                                    );
                                    lower_bound_8(
                                        __tmp_29.as_pointer(),
                                        ParameterObject::bind(__tmp_30.as_pointer()),
                                        ParameterObject::bind(__tmp_31.as_pointer()),
                                        Ptr::<i8>::from_string_literal(b"y"),
                                    )
                                }),
                                ({ Rc::new(RefCell::new((*s.borrow()).begin())) }).as_pointer(),
                            ) {
                                (__tmp_28, __tmp_32) => {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_28).clone()).bind_lvalue_const(),
                                        ((__tmp_32).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }) as i64
                        },
                    ) {
                        (__tmp_23, mut __tmp_27) => {
                            __tmp_23.with_mut(|__v: &mut Stream| __v.put(__tmp_27));
                            (__tmp_23).clone()
                        }
                    },
                    {
                        {
                            temporary!(__tmp_34 = Rc::new(RefCell::new((a).begin())));
                            temporary!(__tmp_35 = Rc::new(RefCell::new((a).end())));
                            temporary!(__tmp_36 = Rc::new(RefCell::new((b).begin())));
                            equal_9(
                                ParameterObject::bind(__tmp_34.as_pointer()),
                                ParameterObject::bind(__tmp_35.as_pointer()),
                                ParameterObject::bind(__tmp_36.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_22, mut __tmp_33) => {
                        __tmp_22.with_mut(|__v: &mut Stream| __v.put(__tmp_33));
                        (__tmp_22).clone()
                    }
                },
                {
                    (match (
                        temporary!(__tmp_39, {
                            temporary!(__tmp_40 = Rc::new(RefCell::new((*s.borrow()).begin())));
                            temporary!(__tmp_41 = Rc::new(RefCell::new((*s.borrow()).end())));
                            remove_10(
                                __tmp_39.as_pointer(),
                                ParameterObject::bind(__tmp_40.as_pointer()),
                                ParameterObject::bind(__tmp_41.as_pointer()),
                                Ptr::<i8>::from_string_literal(b"x"),
                            )
                        }),
                        ({ Rc::new(RefCell::new((*s.borrow()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_38, __tmp_42) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_38).clone()).bind_lvalue_const(),
                                ((__tmp_42).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                },
            ) {
                (__tmp_21, mut __tmp_37) => {
                    __tmp_21.with_mut(|__v: &mut Stream| __v.put(__tmp_37));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn advance_by_11(
    it: LvalueRef<RandomAccessIterator<Vec<i8>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_12(it: LvalueRef<RandomAccessIterator<Vec<i8>>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_11(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_13(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_14(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_43,
                Constructor::construct(
                    __tmp_43.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_44,
                Constructor::construct(
                    __tmp_44.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_13(
                ParameterObject::bind(__tmp_43.as_pointer()),
                ParameterObject::bind(__tmp_44.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn equal_9(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i64>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()) as i64)
                == ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()))
            {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return true;
}
pub fn copy_5(
    __return: Ptr<RandomAccessIterator<i64>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i64>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()) as i64,
                );
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}pub fn copy_6 ( mut first : Ptr< Ptr< i8 > > , mut last : Ptr< Ptr< i8 > > , out : std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ , ) -> std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____{
    let out : Value<std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ >  = Rc::new(RefCell::new(out)) ;
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            {
                temporary!(__tmp_45: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_45 = Rc::new(RefCell::new({
                            let mut __bytes = (first.read()).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , RvalueRef ::bind ( __tmp_45.as_pointer() ) , )
                }
            };
            std_back_insert_iterator_std_vector_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        first.prefix_inc();
    }
    return (*out.borrow()).clone();
}
pub fn replace_3(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    old_value: LvalueRef<Const<Vec<i8>>>,
    new_value: LvalueRef<Const<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let old_value = old_value.const_cast();
    let new_value = new_value.const_cast();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if (&(*(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .upgrade()
                .deref()))
                == (&(*old_value.upgrade().deref()))
            {
                match (
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ) {
                    (__tmp_46,) => {
                        __tmp_46.write({ (*new_value.upgrade().deref()).clone() });
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn fill_1(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            match (
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                { (value).clone() },
            ) {
                (__tmp_47, mut __tmp_48) => {
                    let __s = (__tmp_48).to_c_bytes();
                    __tmp_47.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn fill_2(
    first: ParameterObject<RandomAccessIterator<f64>>,
    last: ParameterObject<RandomAccessIterator<f64>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write((value.read()) as f64);
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn fill_n_4(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut n: i32,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    {
        let mut i: i64 = n as i64;
        'loop_: while i > 0_i64 {
            'for_body: {
                match (
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                    { (value).clone() },
                ) {
                    (__tmp_49, mut __tmp_50) => {
                        let __s = (__tmp_50).to_c_bytes();
                        __tmp_49
                            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
                    }
                };
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
            i.prefix_dec();
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn remove_10(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(match (
        (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
    ) {
        (__tmp_51,) => (value).with_c_str(|__s| {
            (*__tmp_51.upgrade().deref())[..(*__tmp_51.upgrade().deref()).len().saturating_sub(1)]
                == *__s
        }),
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<Vec<i8>>, |out| {
        Constructor::construct(out.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(match (
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ) {
                (__tmp_52,) => (value).with_c_str(|__s| {
                    (*__tmp_52.upgrade().deref())
                        [..(*__tmp_52.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }) {
                match (
                    (Indirection::indirection((out.as_pointer()).bind_lvalue_const())).as_pointer(),
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ) {
                    (__tmp_53, __tmp_54) => {
                        __tmp_53.write(__tmp_54.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                    }
                };
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn lower_bound_8(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        temporary!(__tmp_55: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_55,
                Constructor::construct(
                    __tmp_55.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_56,
                Constructor::construct(
                    __tmp_56.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_14(
                ParameterObject::bind(__tmp_55.as_pointer()),
                ParameterObject::bind(__tmp_56.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<Vec<i8>>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_12(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if {
            basic_string_operator_Less_15(
                LvalueRef::bind(
                    (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ),
                (value).clone(),
            )
        } {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn binary_search_7(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    value: Ptr<i8>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(it, RandomAccessIterator<Vec<i8>>, |it| {
        temporary!(__tmp_57: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_57,
                Constructor::construct(
                    __tmp_57.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_58,
                Constructor::construct(
                    __tmp_58.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_8(
                it.clone(),
                ParameterObject::bind(__tmp_57.as_pointer()),
                ParameterObject::bind(__tmp_58.as_pointer()),
                (value).clone(),
            )
        }
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        basic_string_operator_Less_16(
            (value).clone(),
            LvalueRef::bind(
                (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    }));
}
pub fn allocator_allocate_17(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_18(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_19(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_20(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_21(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_23(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_24(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Ptr<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (args.read()).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
}
pub fn allocator_construct_26(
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
pub fn allocator_construct_27(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(vec![0]);
        __p
    };
}
pub fn allocator_construct_28(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(0_f64);
        __p
    };
}
pub fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_30(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i64>();
        (__p.clone()).write(0_i64);
        __p
    };
}
pub fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_32(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_33(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_34(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<i64>>, mut object: Ptr<i64>) {
    let _a0 = _a0.as_pointer();
}
pub fn basic_string_operator_Less_15(a: LvalueRef<Const<Vec<i8>>>, mut b: Ptr<i8>) -> bool {
    let a = a.const_cast();
    return ((*a.upgrade().deref()).compare_chars(&(b).to_c_bytes()) as i32) < 0;
}
pub fn basic_string_operator_Less_16(mut a: Ptr<i8>, b: LvalueRef<Const<Vec<i8>>>) -> bool {
    let b = b.const_cast();
    return 0 < (*b.upgrade().deref()).compare_chars(&(a).to_c_bytes()) as i32;
}
pub fn __cpp2rust_init_globals() {}
