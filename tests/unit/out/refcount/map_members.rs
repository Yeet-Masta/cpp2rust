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
pub struct std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    base_: BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    pub fn constructor_2(
        this: Ptr<Self>,
        base: ParameterObject<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>>,
    ) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn base(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>>,
    ) {
        let this = this.const_cast();
        Constructor::construct(
            (__return.clone()),
            ((field_ptr!(this, base_)).bind_lvalue_const(),),
        );
        return;
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        object!(
            position,
            (BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>),
            |position| Constructor::construct(
                (position.clone()),
                ((field_ptr!(this, base_)).bind_lvalue_const(),)
            )
        );
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return ((Indirection::indirection((position.as_pointer()).bind_lvalue_const()))
            .as_pointer());
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___,
    > {
        let this = this.as_pointer();
        PrefixDecrement::prefix_decrement((field_ptr!(this, base_)).bind_lvalue()).as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits
    for std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___
{
    type DifferenceType = isize;
    type ValueType = (Value<Vec<i8>>, Value<i32>);
    type Pointer = Ptr<(Value<Vec<i8>>, Value<i32>)>;
    type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    #[offset(0)]
    #[byte_size(8)]
    base_: BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>,
}
impl
    std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    pub fn constructor_2(
        this: Ptr<Self>,
        base: ParameterObject<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>>,
    ) {
        let base = base.as_pointer();
        Constructor::construct(
            (field_ptr!(this, base_)),
            (((base).clone()).bind_lvalue_const(),),
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
        let this = this.const_cast();
        object!(
            position,
            (BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>),
            |position| Constructor::construct(
                (position.clone()),
                ((field_ptr!(this, base_)).bind_lvalue_const(),)
            )
        );
        PrefixDecrement::prefix_decrement((position.as_pointer()).bind_lvalue()).as_pointer();
        return ((Indirection::indirection((position.as_pointer()).bind_lvalue_const()))
            .const_cast());
    }
}
impl IteratorTraits for std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ >>,
    b: LvalueRef<Const<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, ( { std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: base ( LvalueRef::bind((a ).clone()) , __tmp_0.as_pointer() , ) } ) )).bind_lvalue_const(), (temporary!(__tmp_1, ( { std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: base ( LvalueRef::bind((b ).clone()) , __tmp_1.as_pointer() , ) } ) )).bind_lvalue_const())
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
        return ({ (a.read()) } < { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
}
pub fn __cpp2rust_equal_1(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::begin(((a).clone()))));
    let j: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::begin(((b).clone()))));
    'loop_: while (NotEqualComparable::is_not_equal(
        (i.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((a).clone()))))).as_pointer()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (j.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((b).clone()))))).as_pointer()).bind_lvalue_const(),
    )) {
        if !(Cpp17EqualityComparable::is_equal(
            ((Indirection::indirection((i.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
            ((Indirection::indirection((j.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
        )) {
            return false;
        }
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue()).as_pointer();
    }
    return (Cpp17EqualityComparable::is_equal(
        (i.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((a).clone()))))).as_pointer()).bind_lvalue_const(),
    )) && (Cpp17EqualityComparable::is_equal(
        (j.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((b).clone()))))).as_pointer()).bind_lvalue_const(),
    ));
}
pub fn __cpp2rust_less_2(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::begin(((a).clone()))));
    let j: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::begin(((b).clone()))));
    'loop_: while (NotEqualComparable::is_not_equal(
        (i.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((a).clone()))))).as_pointer()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (j.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((b).clone()))))).as_pointer()).bind_lvalue_const(),
    )) {
        if LessThanComparable::is_less(
            ((Indirection::indirection((i.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
            ((Indirection::indirection((j.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
        ) {
            return true;
        }
        if LessThanComparable::is_less(
            ((Indirection::indirection((j.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
            ((Indirection::indirection((i.as_pointer()).bind_lvalue_const())).const_cast())
                .bind_lvalue_const(),
        ) {
            return false;
        }
        PrefixIncrement::prefix_increment((i.as_pointer()).bind_lvalue()).as_pointer();
        PrefixIncrement::prefix_increment((j.as_pointer()).bind_lvalue()).as_pointer();
    }
    return (Cpp17EqualityComparable::is_equal(
        (i.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((a).clone()))))).as_pointer()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (j.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((b).clone()))))).as_pointer()).bind_lvalue_const(),
    ));
}
pub fn operator_eq_3(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (*a.upgrade().deref()).len() } == { (*b.upgrade().deref()).len() })
        && ({ __cpp2rust_equal_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_ne_4(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ operator_eq_3(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_lt_5(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn operator_gt_6(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_2(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn operator_le_7(
    a: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    b: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({ __cpp2rust_less_2(LvalueRef::bind((b).clone()), LvalueRef::bind((a).clone())) });
}
pub fn text_8(__return: Ptr<Vec<i8>>, m: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>) {
    let m = m.const_cast();
    let out: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_out = DestroyGuard::new(&out);
    {
        let __begin1: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
            Rc::new(RefCell::new(Map::begin(((m).clone()))));
        let __end1: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
            Rc::new(RefCell::new(Map::end(((m).clone()))));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let entry: Ptr<(Value<i32>, Value<i8>)> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            {
                let mut __tmp_2 =
                    { (((('0' as i8) as i32) + (*(*entry.upgrade().deref()).0.borrow())) as i8) };
                (*out.borrow_mut()).append_chars(&[(__tmp_2)]);
            };
            {
                let mut __tmp_3 = { (*(*entry.upgrade().deref()).1.borrow()) };
                (*out.borrow_mut()).append_chars(&[(__tmp_3)]);
            };
        }
    }
    __return.write((*out.borrow_mut()).take_chars());
    return;
}
pub fn construct_9() {
    object!(list, (Map<i32, (Value<i32>, Value<i8>)>), |list| {
        temporary!(__tmp_5: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_4: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<CxxAllocator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((3))),
                                Rc::new(RefCell::new(('c' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('a' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((2))),
                                Rc::new(RefCell::new(('b' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('z' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    4
                )))
            );
            temporary!(__tmp_6 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_10(
                list.clone(),
                ParameterObject::bind(__tmp_4.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_9,
                ({ text_8(__tmp_9.as_pointer(), LvalueRef::bind(list.as_pointer()),) })
            ),)
            {
                (__tmp_8,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b3c")).with_c_str(|__s| {
                        (*__tmp_8.upgrade().deref())
                            [..(*__tmp_8.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    object!(range, (Map<i32, (Value<i32>, Value<i8>)>), |range| {
        temporary!(__tmp_10: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10 = Rc::new(RefCell::new(Map::begin((list.as_pointer())))));
            temporary!(__tmp_11 = Rc::new(RefCell::new(Map::find((list.as_pointer()), (3)))));
            map_construct_11(
                range.clone(),
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_13,
                ({ text_8(__tmp_13.as_pointer(), LvalueRef::bind(range.as_pointer()),) })
            ),)
            {
                (__tmp_12,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b")).with_c_str(|__s| {
                        (*__tmp_12.upgrade().deref())
                            [..(*__tmp_12.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_15: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_14: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_15 = Rc::new(RefCell::new(Box::<[_]>::from([(
                            Rc::new(RefCell::new((4))),
                            Rc::new(RefCell::new(('d' as i8)))
                        ),])))
                    )
                    .decay()),
                    1
                )))
            );
            map_operator_Equal_12(
                LvalueRef::bind(range.as_pointer()),
                ParameterObject::bind(__tmp_14.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_17,
                ({ text_8(__tmp_17.as_pointer(), LvalueRef::bind(range.as_pointer()),) })
            ),)
            {
                (__tmp_16,) => {
                    (Ptr::<i8>::from_string_literal(b"4d")).with_c_str(|__s| {
                        (*__tmp_16.upgrade().deref())
                            [..(*__tmp_16.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
}
pub fn insert_13() {
    let m: Value<Map<i32, (Value<i32>, Value<i8>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_m = DestroyGuard::new(&m);
    assert!(({ map_empty_14(LvalueRef::bind(m.as_pointer()),) }));
    let value: Value<(Value<i32>, Value<i8>)> = Rc::new(RefCell::new((
        Rc::new(RefCell::new((1))),
        Rc::new(RefCell::new(('a' as i8))),
    )));
    {
        temporary!(__tmp_18: Value<(Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<(Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*temporary!(
                __tmp_18,
                ({
                    map_insert_15(
                        __tmp_18.as_pointer(),
                        LvalueRef::bind(m.as_pointer()),
                        LvalueRef::bind(value.as_pointer()),
                    )
                })
            )
            .upgrade()
            .deref())
            .1
            .borrow())
                && (!(*(*temporary!(
                    __tmp_19,
                    ({
                        temporary!(
                            __tmp_20 = Rc::new(RefCell::new((
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('b' as i8)))
                            )))
                        );
                        map_insert_16(
                            __tmp_19.as_pointer(),
                            LvalueRef::bind(m.as_pointer()),
                            RvalueRef::bind(__tmp_20.as_pointer()),
                        )
                    })
                )
                .upgrade()
                .deref())
                .1
                .borrow())))
        )
    };
    {
        temporary!(__tmp_21: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<(
                Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                Value<bool>,
            )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_21 = Rc::new(RefCell::new((
                        Rc::new(RefCell::new((5))),
                        Rc::new(RefCell::new(('e' as i8)))
                    )))
                );
                map_insert_17(
                    __v.as_pointer(),
                    LvalueRef::bind(m.as_pointer()),
                    RvalueRef::bind(__tmp_21.as_pointer()),
                )
            });
        }
    };
    {
        temporary!(__tmp_23: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<(Value<i32>, Value<i8>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*Indirection::indirection(
                (temporary!(
                    __tmp_22,
                    ({
                        temporary!(
                            __tmp_23,
                            Constructor::construct(
                                (__tmp_23.as_pointer()),
                                (((Rc::new(RefCell::new(Map::end((m.as_pointer())))))
                                    .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_24 = Rc::new(RefCell::new((
                                Rc::new(RefCell::new((7))),
                                Rc::new(RefCell::new(('g' as i8)))
                            )))
                        );
                        map_insert_18(
                            __tmp_22.as_pointer(),
                            LvalueRef::bind(m.as_pointer()),
                            ParameterObject::bind(__tmp_23.as_pointer()),
                            RvalueRef::bind(__tmp_24.as_pointer()),
                        )
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .borrow())
                == 7)
        )
    };
    object!(mut more, (CxxVector<(Value<i32>, Value<i8>)>), |more| {
        CxxVector::construct(
            (more),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([
                    (
                        Rc::new(RefCell::new((2))),
                        Rc::new(RefCell::new(('b' as i8))),
                    ),
                    (
                        Rc::new(RefCell::new((5))),
                        Rc::new(RefCell::new(('z' as i8))),
                    ),
                ]))))
                .decay()),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_25 = Rc::new(RefCell::new((more).begin())));
            temporary!(__tmp_26 = Rc::new(RefCell::new((more).end())));
            map_insert_19(
                LvalueRef::bind(m.as_pointer()),
                ParameterObject::bind(__tmp_25.as_pointer()),
                ParameterObject::bind(__tmp_26.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_28: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_27: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_28 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((3))),
                                Rc::new(RefCell::new(('c' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((4))),
                                Rc::new(RefCell::new(('d' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    2
                )))
            );
            map_insert_20(
                LvalueRef::bind(m.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (match (temporary!(
                __tmp_30,
                ({ text_8(__tmp_30.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
            ),)
            {
                (__tmp_29,) => {
                    (Ptr::<i8>::from_string_literal(b"1a2b3c4d5e7g")).with_c_str(|__s| {
                        (*__tmp_29.upgrade().deref())
                            [..(*__tmp_29.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            })
        )
    };
    {
        temporary!(__tmp_32: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<(Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((!(*(*temporary!(
                __tmp_31,
                ({
                    temporary!(__tmp_32 = Rc::new(RefCell::new(1)));
                    temporary!(__tmp_33 = Rc::new(RefCell::new(('A' as i8))));
                    map_insert_or_assign_21(
                        __tmp_31.as_pointer(),
                        LvalueRef::bind(m.as_pointer()),
                        RvalueRef::bind(__tmp_32.as_pointer()),
                        RvalueRef::bind(__tmp_33.as_pointer()),
                    )
                })
            )
            .upgrade()
            .deref())
            .1
            .borrow()))
                && (((({
                    (*m.borrow())
                        .get((1))
                        .expect("out of range!")
                        .borrow()
                        .1
                        .as_pointer()
                })
                .read()) as i32)
                    == (('A' as i8) as i32)))
        )
    };
    {
        temporary!(__tmp_35: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<(Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<(Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*temporary!(
                __tmp_34,
                ({
                    temporary!(__tmp_35 = Rc::new(RefCell::new(6)));
                    temporary!(__tmp_36 = Rc::new(RefCell::new(('f' as i8))));
                    map_insert_or_assign_21(
                        __tmp_34.as_pointer(),
                        LvalueRef::bind(m.as_pointer()),
                        RvalueRef::bind(__tmp_35.as_pointer()),
                        RvalueRef::bind(__tmp_36.as_pointer()),
                    )
                })
            )
            .upgrade()
            .deref())
            .1
            .borrow())
                && (!(*(*temporary!(
                    __tmp_37,
                    ({
                        temporary!(__tmp_38 = Rc::new(RefCell::new(6)));
                        temporary!(__tmp_39 = Rc::new(RefCell::new(('x' as i8))));
                        map_try_emplace_22(
                            __tmp_37.as_pointer(),
                            LvalueRef::bind(m.as_pointer()),
                            RvalueRef::bind(__tmp_38.as_pointer()),
                            RvalueRef::bind(__tmp_39.as_pointer()),
                        )
                    })
                )
                .upgrade()
                .deref())
                .1
                .borrow())))
        )
    };
}
pub fn lookup_23() {
    object!(m, (Map<i32, (Value<i32>, Value<i8>)>), |m| {
        temporary!(__tmp_41: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_40: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<CxxAllocator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_40 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_41 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('a' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((3))),
                                Rc::new(RefCell::new(('c' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((5))),
                                Rc::new(RefCell::new(('e' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    3
                )))
            );
            temporary!(__tmp_42 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_43 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_10(
                m.clone(),
                ParameterObject::bind(__tmp_40.as_pointer()),
                LvalueRef::bind(__tmp_42.as_pointer()),
                LvalueRef::bind(__tmp_43.as_pointer()),
            )
        })
    });
    let constant: Ptr<Map<i32, (Value<i32>, Value<i8>)>> = m.as_pointer();
    {
        temporary!(__tmp_44: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(__tmp_44 = Rc::new(RefCell::new(3)));
                map_count_24(
                    LvalueRef::bind(m.as_pointer()),
                    LvalueRef::bind(__tmp_44.as_pointer()),
                )
            }) == 1_usize)
                && (({
                    temporary!(__tmp_45 = Rc::new(RefCell::new(4)));
                    map_count_24(
                        LvalueRef::bind(m.as_pointer()),
                        LvalueRef::bind(__tmp_45.as_pointer()),
                    )
                }) == 0_usize))
        )
    };
    {
        temporary!(__tmp_46: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((*(*Indirection::indirection(
                (temporary!(
                    __tmp_46 = Rc::new(RefCell::new(Map::lower_bound((m.as_pointer()), (3))))
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .borrow())
                == 3)
                && ((*(*Indirection::indirection(
                    (temporary!(
                        __tmp_47 = Rc::new(RefCell::new(Map::upper_bound((m.as_pointer()), (3))))
                    ))
                    .bind_lvalue_const()
                )
                .as_pointer()
                .upgrade()
                .deref())
                .0
                .borrow())
                    == 5))
        )
    };
    {
        temporary!(__tmp_48: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((*(*Indirection::indirection(
                (temporary!(
                    __tmp_48 = Rc::new(RefCell::new(Map::lower_bound(((constant).clone()), (4))))
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .borrow())
                == 5)
        )
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            ((Rc::new(RefCell::new(Map::upper_bound(((constant).clone()), (5))))).as_pointer())
                .bind_lvalue_const(),
            ((Rc::new(RefCell::new(Map::end(((constant).clone()))))).as_pointer())
                .bind_lvalue_const()
        ))
    );
    object!(
        range,
        (
            (
                Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>
            )
        ),
        |range| {
            temporary!(__tmp_49: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_49 = Rc::new(RefCell::new(3)));
                map_equal_range_25(
                    range.clone(),
                    LvalueRef::bind(m.as_pointer()),
                    LvalueRef::bind(__tmp_49.as_pointer()),
                )
            })
        }
    );
    {
        temporary!(__tmp_50: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_50,
                    Constructor::construct(
                        (__tmp_50.as_pointer()),
                        (({ (*range.borrow()).0.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        (__tmp_51.as_pointer()),
                        (({ (*range.borrow()).1.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                distance_26(
                    ParameterObject::bind(__tmp_50.as_pointer()),
                    ParameterObject::bind(__tmp_51.as_pointer()),
                )
            }) == 1_isize)
        )
    };
    (*(*Indirection::indirection(({ (*range.borrow()).0.as_pointer() }).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .borrow_mut()) = ('C' as i8);
    {
        temporary!(__tmp_53: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((((match ((Rc::new(RefCell::new(3))).as_pointer(),) {
                (__tmp_52,) => {
                    ({ (*m.borrow_mut()).subscript_move((__tmp_52), || 0_i8) })
                }
            }
            .read()) as i32)
                == (('C' as i8) as i32))
                && ({
                    temporary!(__tmp_53 = Rc::new(RefCell::new(1)));
                    temporary!(__tmp_54 = Rc::new(RefCell::new(2)));
                    std_less_int_::operator_call(
                        LvalueRef::bind(temporary!(
                            __tmp_55 = Rc::new(RefCell::new(
                                ({ map_key_comp_27(LvalueRef::bind(m.as_pointer()),) })
                            ))
                        )),
                        LvalueRef::bind(__tmp_53.as_pointer()),
                        LvalueRef::bind(__tmp_54.as_pointer()),
                    )
                }))
        )
    };
}
pub fn erase_28() {
    object!(m, (Map<i32, (Value<i32>, Value<i8>)>), |m| {
        temporary!(__tmp_57: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_56: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<CxxAllocator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_56 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_57 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('a' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((2))),
                                Rc::new(RefCell::new(('b' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((3))),
                                Rc::new(RefCell::new(('c' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((4))),
                                Rc::new(RefCell::new(('d' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    4
                )))
            );
            temporary!(__tmp_58 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_59 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_10(
                m.clone(),
                ParameterObject::bind(__tmp_56.as_pointer()),
                LvalueRef::bind(__tmp_58.as_pointer()),
                LvalueRef::bind(__tmp_59.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_61: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (((*(*Indirection::indirection(
                (temporary!(
                    __tmp_60,
                    ({
                        temporary!(
                            __tmp_61,
                            Constructor::construct(
                                (__tmp_61.as_pointer()),
                                (((Rc::new(RefCell::new(Map::begin((m.as_pointer())))))
                                    .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_62,
                            Constructor::construct(
                                (__tmp_62.as_pointer()),
                                (((Rc::new(RefCell::new(Map::find((m.as_pointer()), (3)))))
                                    .as_pointer())
                                .bind_lvalue_const(),)
                            )
                        );
                        map_erase_29(
                            __tmp_60.as_pointer(),
                            LvalueRef::bind(m.as_pointer()),
                            ParameterObject::bind(__tmp_61.as_pointer()),
                            ParameterObject::bind(__tmp_62.as_pointer()),
                        )
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .0
            .borrow())
                == 3)
                && (match (temporary!(
                    __tmp_64,
                    ({ text_8(__tmp_64.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
                ),)
                {
                    (__tmp_63,) => {
                        (Ptr::<i8>::from_string_literal(b"3c4d")).with_c_str(|__s| {
                            (*__tmp_63.upgrade().deref())
                                [..(*__tmp_63.upgrade().deref()).len().saturating_sub(1)]
                                == *__s
                        })
                    }
                }))
        )
    };
    object!(other, (Map<i32, (Value<i32>, Value<i8>)>), |other| {
        temporary!(__tmp_66: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_65: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<CxxAllocator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_65 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_66 = Rc::new(RefCell::new(Box::<[_]>::from([(
                            Rc::new(RefCell::new((9))),
                            Rc::new(RefCell::new(('i' as i8)))
                        ),])))
                    )
                    .decay()),
                    1
                )))
            );
            temporary!(__tmp_67 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_68 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_10(
                other.clone(),
                ParameterObject::bind(__tmp_65.as_pointer()),
                LvalueRef::bind(__tmp_67.as_pointer()),
                LvalueRef::bind(__tmp_68.as_pointer()),
            )
        })
    });
    ({
        map_swap_30(
            LvalueRef::bind(m.as_pointer()),
            LvalueRef::bind(other.as_pointer()),
        )
    });
    {
        temporary!(__tmp_70: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((match (temporary!(
                __tmp_70,
                ({ text_8(__tmp_70.as_pointer(), LvalueRef::bind(m.as_pointer()),) })
            ),)
            {
                (__tmp_69,) => {
                    (Ptr::<i8>::from_string_literal(b"9i")).with_c_str(|__s| {
                        (*__tmp_69.upgrade().deref())
                            [..(*__tmp_69.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }) && (match (temporary!(
                __tmp_72,
                ({ text_8(__tmp_72.as_pointer(), LvalueRef::bind(other.as_pointer()),) })
            ),)
            {
                (__tmp_71,) => {
                    (Ptr::<i8>::from_string_literal(b"3c4d")).with_c_str(|__s| {
                        (*__tmp_71.upgrade().deref())
                            [..(*__tmp_71.upgrade().deref()).len().saturating_sub(1)]
                            == *__s
                    })
                }
            }))
        )
    };
    ({ map_clear_31(LvalueRef::bind(m.as_pointer())) });
    assert!(
        (({ map_empty_14(LvalueRef::bind(m.as_pointer()),) })
            && (Cpp17EqualityComparable::is_equal(
                ((Rc::new(RefCell::new(Map::begin((m.as_pointer()))))).as_pointer())
                    .bind_lvalue_const(),
                ((Rc::new(RefCell::new(Map::end((m.as_pointer()))))).as_pointer())
                    .bind_lvalue_const()
            )))
    );
}
pub fn compare_32() {
    object!(a, (Map<i32, (Value<i32>, Value<i8>)>), |a| {
        temporary!(__tmp_74: Value<Box<[ (Value<i32>, Value<i8>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_73: Value<CxxInitializerList<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<std_less_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<CxxAllocator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_73 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_74 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new((1))),
                                Rc::new(RefCell::new(('a' as i8)))
                            ),
                            (
                                Rc::new(RefCell::new((2))),
                                Rc::new(RefCell::new(('b' as i8)))
                            ),
                        ])))
                    )
                    .decay()),
                    2
                )))
            );
            temporary!(__tmp_75 = Rc::new(RefCell::new(<std_less_int_>::default())));
            temporary!(__tmp_76 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_10(
                a.clone(),
                ParameterObject::bind(__tmp_73.as_pointer()),
                LvalueRef::bind(__tmp_75.as_pointer()),
                LvalueRef::bind(__tmp_76.as_pointer()),
            )
        })
    });
    object!(b, (Map<i32, (Value<i32>, Value<i8>)>), |b| {
        Constructor::construct((b.clone()), ((a.as_pointer()).bind_lvalue_const(),))
    });
    assert!(
        ((({
            operator_eq_3(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && (!({
            operator_ne_4(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }))) && ({
            operator_le_7(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }))
    );
    {
        temporary!(__tmp_78: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_78 = Rc::new(RefCell::new(2))),) {
            (__tmp_77,) => ({ (*b.borrow_mut()).subscript_move((__tmp_77), || 0_i8) }),
        }
        .write(('c' as i8))
    };
    assert!(
        ((({
            operator_ne_4(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }) && ({
            operator_lt_5(
                LvalueRef::bind(a.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        })) && ({
            operator_gt_6(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }))
    );
}
pub fn reverse_33() {
    object!(m, (Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>), |m| {
        temporary!(__tmp_80: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_79: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<std_less_std_basic_string_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_79 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_80 = Rc::new(RefCell::new(Box::<[_]>::from([
                            (
                                Rc::new(RefCell::new(
                                    ({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })
                                )),
                                Rc::new(RefCell::new((1)))
                            ),
                            (
                                Rc::new(RefCell::new(
                                    ({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })
                                )),
                                Rc::new(RefCell::new((2)))
                            ),
                            (
                                Rc::new(RefCell::new(
                                    ({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })
                                )),
                                Rc::new(RefCell::new((3)))
                            ),
                        ])))
                    )
                    .decay()),
                    3
                )))
            );
            temporary!(
                __tmp_81 = Rc::new(RefCell::new(<std_less_std_basic_string_char__>::default()))
            );
            temporary!(__tmp_82 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            map_construct_34(
                m.clone(),
                ParameterObject::bind(__tmp_79.as_pointer()),
                LvalueRef::bind(__tmp_81.as_pointer()),
                LvalueRef::bind(__tmp_82.as_pointer()),
            )
        })
    });
    let keys: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_keys = DestroyGuard::new(&keys);
    {
        let it : Value<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(( { map_rbegin_35 ( LvalueRef ::bind ( m .as_pointer() ) , ) } ) )) ;
        'loop_: while {
            temporary!(__tmp_83: Value<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_83 = Rc::new(RefCell::new(
                        ({ map_rend_36(LvalueRef::bind(m.as_pointer()),) })
                    ))
                );
                operator_ne_0(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_83.as_pointer()),
                )
            })
        } {
            'for_body: {
                {
                    ((*keys.borrow_mut()) ).append_chars(((*(( * ( { std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).0.borrow()) ).chars());
                };
                (*(( * ( { std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(it .as_pointer() ) , ) } ) .upgrade().deref() ) ).1.borrow_mut()) *= 2 ;
            }
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_inc_8 ( LvalueRef::bind(it .as_pointer() ) , ) ;
        }
    }
    {
        temporary!(__tmp_85: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!((( ( (Ptr::<i8 >::from_string_literal(b"cba" ) ).with_c_str(|__s| ((*keys.borrow()) )[..((*keys.borrow()) ).len().saturating_sub(1)] == *__s) ) && ( ( (match (temporary!(__tmp_85 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))),) { (__tmp_84,) => { ({ ((*m.borrow_mut()) ).subscript_move((__tmp_84 ), || 0_i32) }) } } .read()) == 6 ) ) ) && ( ( (*(( * ( { std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(( { map_crbegin_37 ( LvalueRef ::bind ( m .as_pointer() ) , ) } ) )))) , ) } ) .upgrade().deref() ) ).1.borrow()) == 6 ) ) ))
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ construct_9() });
    ({ insert_13() });
    ({ lookup_23() });
    ({ erase_28() });
    ({ compare_32() });
    ({ reverse_33() });
    return 0;
}
pub fn distance_between_38(
    first: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    last: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    _a2: InputIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            n.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn distance_26(
    first: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    last: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_87: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_87,
                Constructor::construct(
                    (__tmp_87.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_88,
                Constructor::construct(
                    (__tmp_88.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_38(
                ParameterObject::bind(__tmp_87.as_pointer()),
                ParameterObject::bind(__tmp_88.as_pointer()),
                InputIteratorTag,
            )
        })
    };
}
pub fn map_construct_10(
    __return: Ptr<Map<i32, (Value<i32>, Value<i8>)>>,
    list: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)>>,
    _a1: LvalueRef<Const<std_less_int_>>,
    _a2: LvalueRef<Const<CxxAllocator<(Value<i32>, Value<i8>)>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let map: Value<Map<i32, (Value<i32>, Value<i8>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_map = DestroyGuard::new(&map);
    {
        let __begin0: Value<Ptr<(Value<i32>, Value<i8>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).begin() })));
        let __end0: Value<Ptr<(Value<i32>, Value<i8>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<(Value<i32>, Value<i8>)> = (*__begin0.borrow()).clone();
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_39(
                        __v.as_pointer(),
                        LvalueRef::bind(map.as_pointer()),
                        LvalueRef::bind((value).clone()),
                    )
                });
            };
        }
    }
    __return.write(std::mem::take((&mut (*map.borrow_mut()))));
    return;
}
pub fn map_construct_34(
    __return: Ptr<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>>,
    list: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)>>,
    _a1: LvalueRef<Const<std_less_std_basic_string_char__>>,
    _a2: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let map: Value<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_map = DestroyGuard::new(&map);
    {
        let __begin0: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).begin() })));
        let __end0: Value<Ptr<(Value<Vec<i8>>, Value<i32>)>> =
            Rc::new(RefCell::new(({ (*list.upgrade().deref()).end() })));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let value: Ptr<(Value<Vec<i8>>, Value<i32>)> = (*__begin0.borrow()).clone();
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_40(
                        __v.as_pointer(),
                        LvalueRef::bind(map.as_pointer()),
                        LvalueRef::bind((value).clone()),
                    )
                });
            };
        }
    }
    __return.write(std::mem::take((&mut (*map.borrow_mut()))));
    return;
}
pub fn map_construct_11(
    __return: Ptr<Map<i32, (Value<i32>, Value<i8>)>>,
    first: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    last: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let map: Value<Map<i32, (Value<i32>, Value<i8>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_map = DestroyGuard::new(&map);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_15(
                        __v.as_pointer(),
                        LvalueRef::bind(map.as_pointer()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                });
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write(std::mem::take((&mut (*map.borrow_mut()))));
    return;
}
pub fn map_operator_Equal_12(
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    list: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)>>,
) -> LvalueRef<Map<i32, (Value<i32>, Value<i8>)>> {
    let list = list.as_pointer();
    let self_ = self_.as_pointer();
    ({ map_clear_31(LvalueRef::bind((self_).clone())) });
    ({
        map_insert_41(
            LvalueRef::bind((self_).clone()),
            ({ (*list.upgrade().deref()).begin() }),
            ({ (*list.upgrade().deref()).end() }),
        )
    });
    return LvalueRef::bind((self_).clone());
}
pub fn map_rbegin_35(
    self_: LvalueRef<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>>,
) -> std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_89: Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_89 = Rc::new(RefCell::new(Map::end(((self_ ).clone())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn map_crbegin_37(
    self_: LvalueRef<Const<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>>>,
) -> std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    let self_ = self_.const_cast();
    {
        temporary!(__tmp_90: Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_90 = Rc::new(RefCell::new(Map::end(((self_ ).clone())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn map_rend_36(
    self_: LvalueRef<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>>,
) -> std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    let self_ = self_.as_pointer();
    {
        temporary!(__tmp_91: Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            let __v: Value<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(__v.as_pointer(), ParameterObject::bind(temporary!(__tmp_91 = Rc::new(RefCell::new(Map::begin(((self_ ).clone())) )))) ) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    };
}
pub fn map_cend_42(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    self_: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
) {
    let self_ = self_.const_cast();
    __return.write(Map::end(((self_).clone())));
    return;
}
pub fn map_empty_14(self_: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>) -> bool {
    let self_ = self_.const_cast();
    return ((*self_.upgrade().deref()).len() == 0_usize);
}
pub fn map_insert_39(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<i8>)>>,
) {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i8>),
            CxxAllocator<(Value<i32>, Value<i8>)>,
            _,
            _,
        >((
            Rc::new(RefCell::new(({ (*(*value.upgrade().deref()).0.borrow()) }))),
            Rc::new(RefCell::new(({ (*(*value.upgrade().deref()).1.borrow()) }))),
        ));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_40(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<Vec<i8>>, Value<i32>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<Vec<i8>, (Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<Vec<i8>>, Value<i32>),
            CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
            _,
            _,
        >((
            <LvalueRef<Const<Vec<i8>>>>::bind({ (*value.upgrade().deref()).0.as_pointer() }),
            <LvalueRef<Const<i32>>>::bind({ (*value.upgrade().deref()).1.as_pointer() }),
        ));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_16(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    value: RvalueRef<(Value<i32>, Value<i8>)>,
) {
    let self_ = self_.as_pointer();
    let value = value.as_pointer();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i8>),
            CxxAllocator<(Value<i32>, Value<i8>)>,
            _,
            _,
        >((
            <LvalueRef<Const<i32>>>::bind({ (*value.upgrade().deref()).0.as_pointer() }),
            <RvalueRef<i8>>::bind({ (*value.upgrade().deref()).1.as_pointer() }),
        ));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_15(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    value: LvalueRef<(Value<i32>, Value<i8>)>,
) {
    let self_ = self_.as_pointer();
    let value = value.as_pointer();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i8>),
            CxxAllocator<(Value<i32>, Value<i8>)>,
            _,
            _,
        >({
            let __v: Value<(Value<i32>, Value<i8>)> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Constructor::construct((__v.as_pointer()), (((value).clone()).bind_lvalue_const(),));
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        });
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_17(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    value: RvalueRef<(Value<i32>, Value<i8>)>,
) {
    let self_ = self_.as_pointer();
    let value = value.as_pointer();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i8>),
            CxxAllocator<(Value<i32>, Value<i8>)>,
            _,
            _,
        >((<RvalueRef<(Value<i32>, Value<i8>)>>::bind((value).clone()),));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_43(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    value: LvalueRef<(Value<i32>, Value<i8>)>,
) {
    let self_ = self_.as_pointer();
    let value = value.as_pointer();
    __return.write({
        let __entry = map_emplace_constructed::<
            (Value<i32>, Value<i8>),
            CxxAllocator<(Value<i32>, Value<i8>)>,
            _,
            _,
        >((<LvalueRef<(Value<i32>, Value<i8>)>>::bind((value).clone()),));
        let (__it, __inserted) = Map::emplace(
            ((self_).clone()).bind_lvalue().as_pointer(),
            &__entry.0.as_pointer().into(),
            || __entry,
        );
        (
            Rc::new(RefCell::new(__it)),
            Rc::new(RefCell::new(__inserted)),
        )
    });
    return;
}
pub fn map_insert_18(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    hint: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    value: RvalueRef<(Value<i32>, Value<i8>)>,
) {
    let hint = hint.as_pointer();
    let self_ = self_.as_pointer();
    let value = value.as_pointer();
    {
        temporary!(__tmp_92: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let _ = (temporary!(
                __tmp_92,
                Constructor::construct(
                    (__tmp_92.as_pointer()),
                    (((hint).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i8>),
                CxxAllocator<(Value<i32>, Value<i8>)>,
                _,
                _,
            >((
                <LvalueRef<Const<i32>>>::bind({ (*value.upgrade().deref()).0.as_pointer() }),
                <RvalueRef<i8>>::bind({ (*value.upgrade().deref()).1.as_pointer() }),
            ));
            (__return.clone()).write(
                Map::emplace(
                    ((self_).clone()).bind_lvalue().as_pointer(),
                    &__entry.0.as_pointer().into(),
                    || __entry,
                )
                .0,
            )
        }
    };
    return;
}
pub fn map_insert_19(
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i8>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<i8>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_43(
                        __v.as_pointer(),
                        LvalueRef::bind((self_).clone()),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                });
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn map_insert_41(
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    mut first: Ptr<(Value<i32>, Value<i8>)>,
    mut last: Ptr<(Value<i32>, Value<i8>)>,
) {
    let self_ = self_.as_pointer();
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            {
                let __v: Value<(
                    Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
                    Value<bool>,
                )> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                ({
                    map_insert_39(
                        __v.as_pointer(),
                        LvalueRef::bind((self_).clone()),
                        LvalueRef::bind((first).clone()),
                    )
                });
            };
        }
        first.prefix_inc();
    }
}
pub fn map_insert_20(
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    list: ParameterObject<CxxInitializerList<(Value<i32>, Value<i8>)>>,
) {
    let list = list.as_pointer();
    let self_ = self_.as_pointer();
    ({
        map_insert_41(
            LvalueRef::bind((self_).clone()),
            ({ (*list.upgrade().deref()).begin() }),
            ({ (*list.upgrade().deref()).end() }),
        )
    });
}
pub fn map_insert_or_assign_21(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    key: RvalueRef<i32>,
    value: RvalueRef<i8>,
) {
    let self_ = self_.as_pointer();
    let key = key.as_pointer();
    let value = value.as_pointer();
    let position: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::find(((self_).clone()), (key.read()))));
    if Cpp17EqualityComparable::is_equal(
        (position.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((self_).clone()))))).as_pointer()).bind_lvalue_const(),
    ) {
        __return.write({
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i8>),
                CxxAllocator<(Value<i32>, Value<i8>)>,
                _,
                _,
            >((
                <RvalueRef<i32>>::bind((key).clone()),
                <RvalueRef<i8>>::bind((value).clone()),
            ));
            let (__it, __inserted) = Map::emplace(
                ((self_).clone()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        });
        return;
    }
    (*(*Indirection::indirection((position.as_pointer()).bind_lvalue_const())
        .as_pointer()
        .upgrade()
        .deref())
    .1
    .borrow_mut()) = (value.read());
    __return.write((
        Rc::new(RefCell::new(({ (*position.borrow()).clone() }))),
        Rc::new(RefCell::new((false))),
    ));
    return;
}
pub fn map_try_emplace_22(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<bool>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    key: RvalueRef<i32>,
    args: RvalueRef<i8>,
) {
    let self_ = self_.as_pointer();
    let key = key.as_pointer();
    let args = args.as_pointer();
    let position: Value<BidirectionalIterator<(Value<i32>, Value<i8>)>> =
        Rc::new(RefCell::new(Map::find(((self_).clone()), (key.read()))));
    if NotEqualComparable::is_not_equal(
        (position.as_pointer()).bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((self_).clone()))))).as_pointer()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new(({ (*position.borrow()).clone() }))),
            Rc::new(RefCell::new((false))),
        ));
        return;
    }
    __return.write({
        temporary!(__tmp_93: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __entry = map_emplace_constructed::<
                (Value<i32>, Value<i8>),
                CxxAllocator<(Value<i32>, Value<i8>)>,
                _,
                _,
            >((
                <RvalueRef<i32>>::bind((key).clone()),
                <RvalueRef<i8>>::bind(temporary!(__tmp_93 = Rc::new(RefCell::new((args.read()))))),
            ));
            let (__it, __inserted) = Map::emplace(
                ((self_).clone()).bind_lvalue().as_pointer(),
                &__entry.0.as_pointer().into(),
                || __entry,
            );
            (
                Rc::new(RefCell::new(__it)),
                Rc::new(RefCell::new(__inserted)),
            )
        }
    });
    return;
}
pub fn map_erase_29(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    first: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    last: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let self_ = self_.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        {
            temporary!(__tmp_95: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_94: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                ((first).clone()).bind_lvalue(),
                (temporary!(
                    __tmp_94,
                    Constructor::construct(
                        (__tmp_94.as_pointer()),
                        (((Rc::new(RefCell::new(Map::erase(
                            ((self_).clone()),
                            (temporary!(
                                __tmp_95,
                                Constructor::construct(
                                    (__tmp_95.as_pointer()),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            ))
                            .bind_parameter_object()
                        ))))
                        .as_pointer())
                        .bind_lvalue_const(),)
                    )
                ))
                .bind_rvalue(),
            )
            .as_pointer()
        };
    }
    __return .write ( if { temporary!(__tmp_96: Value<BidirectionalIterator<(Value<i32>, Value<i8>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));Cpp17EqualityComparable::is_equal(((first ).clone()).bind_lvalue_const(), (temporary!(__tmp_96, ( { map_cend_42 ( __tmp_96.as_pointer() , LvalueRef ::bind ( (self_ ).clone() ) , ) } ) )).bind_lvalue_const()) } { Map::end(((self_ ).clone())) } else { Map::find(((self_ ).clone()), ({ (*(( * Indirection::indirection(((first ).clone()).bind_lvalue_const()).as_pointer() .upgrade().deref() ) ).0.borrow())  })) } ) ;
    return;
}
pub fn map_clear_31(self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>) {
    let self_ = self_.as_pointer();
    'loop_: while !({ map_empty_14(LvalueRef::bind((self_).clone())) }) {
        Map::erase(
            ((self_).clone()),
            ((Rc::new(RefCell::new(Map::begin(((self_).clone()))))).as_pointer())
                .bind_parameter_object(),
        );
    }
}
pub fn map_swap_30(
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    other: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
) {
    let self_ = self_.as_pointer();
    let other = other.as_pointer();
    swap(
        ((self_).clone()).bind_lvalue(),
        ((other).clone()).bind_lvalue(),
    );
}
pub fn map_count_24(
    self_: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>,
    key: LvalueRef<Const<i32>>,
) -> usize {
    let self_ = self_.const_cast();
    let key = key.const_cast();
    return (if Cpp17EqualityComparable::is_equal(
        ((Rc::new(RefCell::new(Map::find(((self_).clone()), (key.read()))))).as_pointer())
            .bind_lvalue_const(),
        ((Rc::new(RefCell::new(Map::end(((self_).clone()))))).as_pointer()).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    } as usize);
}
pub fn map_equal_range_25(
    __return: Ptr<(
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
        Value<BidirectionalIterator<(Value<i32>, Value<i8>)>>,
    )>,
    self_: LvalueRef<Map<i32, (Value<i32>, Value<i8>)>>,
    key: LvalueRef<Const<i32>>,
) {
    let self_ = self_.as_pointer();
    let key = key.const_cast();
    __return.write((
        Rc::new(RefCell::new(
            (Map::lower_bound(((self_).clone()), (key.read()))),
        )),
        Rc::new(RefCell::new(
            (Map::upper_bound(((self_).clone()), (key.read()))),
        )),
    ));
    return;
}
pub fn map_key_comp_27(_a0: LvalueRef<Const<Map<i32, (Value<i32>, Value<i8>)>>>) -> std_less_int_ {
    let _a0 = _a0.const_cast();
    return <std_less_int_>::default();
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
        (LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<i32>>),
        OrphanRuleMarker,
    > for (Value<Vec<i8>>, Value<i32>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
        p: Ptr<(Value<Vec<i8>>, Value<i32>)>,
        __args: (LvalueRef<Const<Vec<i8>>>, LvalueRef<Const<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.const_cast();
        let args_3 = args_3.const_cast();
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
        CxxAllocator<(Value<i32>, Value<i8>)>,
        (LvalueRef<Const<i32>>, RvalueRef<i8>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i8>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i8>)>>,
        p: Ptr<(Value<i32>, Value<i8>)>,
        __args: (LvalueRef<Const<i32>>, RvalueRef<i8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.const_cast();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i8>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i8>)>,
        (RvalueRef<(Value<i32>, Value<i8>)>,),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i8>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i8>)>>,
        p: Ptr<(Value<i32>, Value<i8>)>,
        __args: (RvalueRef<(Value<i32>, Value<i8>)>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i8>)>();
            Constructor::construct((__p.clone()), (((args).clone()).bind_rvalue(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i8>)>,
        (LvalueRef<(Value<i32>, Value<i8>)>,),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i8>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i8>)>>,
        p: Ptr<(Value<i32>, Value<i8>)>,
        __args: (LvalueRef<(Value<i32>, Value<i8>)>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i8>)>();
            Constructor::construct((__p.clone()), (((args).clone()).bind_lvalue_const(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Value<i32>, Value<i8>)>,
        (RvalueRef<i32>, RvalueRef<i8>),
        OrphanRuleMarker,
    > for (Value<i32>, Value<i8>)
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Value<i32>, Value<i8>)>>,
        p: Ptr<(Value<i32>, Value<i8>)>,
        __args: (RvalueRef<i32>, RvalueRef<i8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<(Value<i32>, Value<i8>)>();
            (__p.clone()).write((
                Rc::new(RefCell::new((args_2.read()))),
                Rc::new(RefCell::new((args_3.read()))),
            ));
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
