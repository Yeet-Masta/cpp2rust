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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___
{
    base_: BidirectionalIterator<(Vec<libc::c_char>, i32)>,
}
impl std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<BidirectionalIterator<(Vec<libc::c_char>, i32)>>,
    ) {
        let base = (base.as_ptr() as *mut BidirectionalIterator<(Vec<libc::c_char>, i32)>);
        Constructor::construct((&raw mut (*this).base_), ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
        __return: *mut BidirectionalIterator<(Vec<libc::c_char>, i32)>,
    ) {
        let this = (this.as_ptr() as *const std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ );
        Constructor::construct((__return), ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut (Vec<libc::c_char>, i32) {
        let this = (this.as_ptr() as *const std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ );
        object!(
            position,
            (BidirectionalIterator<(Vec<libc::c_char>, i32)>),
            |position| Constructor::construct((position), ((&(*this).base_).bind_lvalue_const(),))
        );
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return ((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
            as *mut (Vec<libc::c_char>, i32));
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<
        std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___,
    > {
        let this = (this.as_ptr() as *mut std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ );
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___
{
    type DifferenceType = isize;
    type ValueType = (Vec<libc::c_char>, i32);
    type Pointer = *mut (Vec<libc::c_char>, i32);
    type Reference = LvalueRef<(Vec<libc::c_char>, i32)>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    base_: BidirectionalIterator<(Vec<libc::c_char>, i32)>,
}
impl
    std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    pub unsafe fn constructor_2(
        this: *mut Self,
        base: ParameterObject<BidirectionalIterator<(Vec<libc::c_char>, i32)>>,
    ) {
        let base = (base.as_ptr() as *mut BidirectionalIterator<(Vec<libc::c_char>, i32)>);
        Constructor::construct((&raw mut (*this).base_), ((base).bind_lvalue_const(),));
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const (Vec<libc::c_char>, i32) {
        let this = (this.as_ptr() as *const std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ );
        object!(
            position,
            (BidirectionalIterator<(Vec<libc::c_char>, i32)>),
            |position| Constructor::construct((position), ((&(*this).base_).bind_lvalue_const(),))
        );
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return ((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
            as *const (Vec<libc::c_char>, i32));
    }
}
impl IteratorTraits for std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ { type DifferenceType = isize ; type ValueType = (Vec<libc::c_char>, i32) ; type Pointer = *const (Vec<libc::c_char>, i32) ; type Reference = LvalueRef<Const<(Vec<libc::c_char>, i32) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ >>,
    b: LvalueRef<Const<std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ );
    let b = (b.as_ptr() as *const std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ );
    return {
        temporary!(__tmp_0: BidirectionalIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: BidirectionalIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_0, std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: u8,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_std_basic_string_char__);
        let a = (a.as_ptr() as *const Vec<libc::c_char>);
        let b = (b.as_ptr() as *const Vec<libc::c_char>);
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
pub unsafe fn __cpp2rust_equal_1(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let mut i: BidirectionalIterator<(i32, libc::c_char)> = (*a).begin();
    let mut j: BidirectionalIterator<(i32, libc::c_char)> = (*b).begin();
    'loop_: while (NotEqualComparable::is_not_equal(
        (&mut i).bind_lvalue_const(),
        (&mut ((*a).end())).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut j).bind_lvalue_const(),
        (&mut ((*b).end())).bind_lvalue_const(),
    )) {
        if !(Cpp17EqualityComparable::is_equal(
            ((Indirection::indirection((&mut i).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((Indirection::indirection((&mut j).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        )) {
            return false;
        }
        PrefixIncrement::prefix_increment((&mut i).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut j).bind_lvalue()).as_ptr();
    }
    return (Cpp17EqualityComparable::is_equal(
        (&mut i).bind_lvalue_const(),
        (&mut ((*a).end())).bind_lvalue_const(),
    )) && (Cpp17EqualityComparable::is_equal(
        (&mut j).bind_lvalue_const(),
        (&mut ((*b).end())).bind_lvalue_const(),
    ));
}
pub unsafe fn __cpp2rust_less_2(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let mut i: BidirectionalIterator<(i32, libc::c_char)> = (*a).begin();
    let mut j: BidirectionalIterator<(i32, libc::c_char)> = (*b).begin();
    'loop_: while (NotEqualComparable::is_not_equal(
        (&mut i).bind_lvalue_const(),
        (&mut ((*a).end())).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut j).bind_lvalue_const(),
        (&mut ((*b).end())).bind_lvalue_const(),
    )) {
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut i).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((Indirection::indirection((&mut j).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        ) {
            return true;
        }
        if LessThanComparable::is_less(
            ((Indirection::indirection((&mut j).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
            ((Indirection::indirection((&mut i).bind_lvalue_const())).as_ptr()
                as *const (i32, libc::c_char))
                .bind_lvalue_const(),
        ) {
            return false;
        }
        PrefixIncrement::prefix_increment((&mut i).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((&mut j).bind_lvalue()).as_ptr();
    }
    return (Cpp17EqualityComparable::is_equal(
        (&mut i).bind_lvalue_const(),
        (&mut ((*a).end())).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (&mut j).bind_lvalue_const(),
        (&mut ((*b).end())).bind_lvalue_const(),
    ));
}
pub unsafe fn operator_eq_3(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return (((*a).len()) == ((*b).len()))
        && (__cpp2rust_equal_1(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_ne_4(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return !({
        let _a: *const Map<i32, (i32, libc::c_char)> = a;
        operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
pub unsafe fn operator_lt_5(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return __cpp2rust_less_2(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn operator_gt_6(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return __cpp2rust_less_2(LvalueRef::bind(b), LvalueRef::bind(a));
}
pub unsafe fn operator_le_7(
    a: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    b: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> bool {
    let a = (a.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let b = (b.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return !(__cpp2rust_less_2(LvalueRef::bind(b), LvalueRef::bind(a)));
}
pub unsafe fn text_8(
    __return: *mut Vec<libc::c_char>,
    m: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) {
    let m = (m.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let mut out: Vec<libc::c_char> = vec![0];
    let _dtor_out = DestroyGuard::new(&raw mut out);
    {
        let mut __begin1: BidirectionalIterator<(i32, libc::c_char)> = (*m).begin();
        let mut __end1: BidirectionalIterator<(i32, libc::c_char)> = (*m).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let entry: *const (i32, libc::c_char) =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const (i32, libc::c_char)));
            {
                (out).append_chars(&[
                    (((('0' as libc::c_char) as i32) + ((*entry).0)) as libc::c_char)
                ]);
            };
            {
                (out).append_chars(&[((*entry).1)]);
            };
        }
    }
    __return.write(std::mem::replace((&mut out), vec![0]));
    return;
}
pub unsafe fn construct_9() {
    object!(list, (Map<i32, (i32, libc::c_char)>), |list| {
        temporary!(__tmp_3: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_2: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_5: CxxAllocator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_2 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_3 = [
                            ((3), ('c' as libc::c_char)),
                            ((1), ('a' as libc::c_char)),
                            ((2), ('b' as libc::c_char)),
                            ((1), ('z' as libc::c_char)),
                        ]
                    ) as *const (i32, libc::c_char)),
                    4
                )
            );
            temporary!(__tmp_4 = <std_less_int_>::default());
            temporary!(__tmp_5 = CxxAllocator::zero_init());
            map_construct_10(
                list,
                ParameterObject::bind(&mut __tmp_2),
                LvalueRef::bind(&mut __tmp_4),
                LvalueRef::bind(&mut __tmp_5),
            )
        })
    });
    {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_6, text_8(&raw mut __tmp_6, LvalueRef::bind(&list),))) == {
                std::slice::from_raw_parts(
                    (c"1a2b3c".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    object!(range, (Map<i32, (i32, libc::c_char)>), |range| {
        temporary!(__tmp_7: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_7 = (list).begin());
            temporary!(__tmp_8 = (list).find((&3)));
            map_construct_11(
                range,
                ParameterObject::bind(&mut __tmp_7),
                ParameterObject::bind(&mut __tmp_8),
            )
        })
    });
    {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_9, text_8(&raw mut __tmp_9, LvalueRef::bind(&range),))) == {
                std::slice::from_raw_parts(
                    (c"1a2b".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_11: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_10: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_10 = CxxInitializerList::new(
                    (temporary!(__tmp_11 = [((4), ('d' as libc::c_char)),])
                        as *const (i32, libc::c_char)),
                    1
                )
            );
            map_operator_Equal_12(
                LvalueRef::bind(&mut range),
                ParameterObject::bind(&mut __tmp_10),
            )
        })
    };
    {
        temporary!(__tmp_12: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(
                __tmp_12,
                text_8(&raw mut __tmp_12, LvalueRef::bind(&range),)
            )) == {
                std::slice::from_raw_parts(
                    (c"4d".as_ptr()),
                    (0..).take_while(|&i| *(c"4d".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        )
    };
}
pub unsafe fn insert_13() {
    let mut m: Map<i32, (i32, libc::c_char)> = Map::new();
    let _dtor_m = DestroyGuard::new(&raw mut m);
    assert!((map_empty_14(LvalueRef::bind(&m),)));
    let mut value: (i32, libc::c_char) = ((1), ('a' as libc::c_char));
    {
        temporary!(__tmp_13: (BidirectionalIterator<(i32, libc::c_char)>, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_15: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_14: (BidirectionalIterator<(i32, libc::c_char)>, bool) = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_13,
                map_insert_15(
                    &raw mut __tmp_13,
                    LvalueRef::bind(&mut m),
                    LvalueRef::bind(&mut value),
                )
            ))
            .1) && (!((*temporary!(
                __tmp_14,
                ({
                    temporary!(__tmp_15 = ((1), ('b' as libc::c_char)));
                    map_insert_16(
                        &raw mut __tmp_14,
                        LvalueRef::bind(&mut m),
                        RvalueRef::bind(&mut __tmp_15),
                    )
                })
            ))
            .1)))
        )
    };
    {
        temporary!(__tmp_16: (i32, libc::c_char) = ZeroInitialization::zero_init());
        {
            let mut __v: (BidirectionalIterator<(i32, libc::c_char)>, bool) =
                ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_16 = ((5), ('e' as libc::c_char)));
                map_insert_17(
                    &raw mut __v,
                    LvalueRef::bind(&mut m),
                    RvalueRef::bind(&mut __tmp_16),
                )
            });
        }
    };
    {
        temporary!(__tmp_18: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: (i32, libc::c_char) = ZeroInitialization::zero_init());
        temporary!(__tmp_17: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(
                    __tmp_17,
                    ({
                        let _self_: *mut Map<i32, (i32, libc::c_char)> = &mut m;
                        temporary!(
                            __tmp_18,
                            Constructor::construct(
                                (&raw mut __tmp_18),
                                ((&mut ((m).end())).bind_lvalue_const(),)
                            )
                        );
                        temporary!(__tmp_19 = ((7), ('g' as libc::c_char)));
                        map_insert_18(
                            &raw mut __tmp_17,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_18),
                            RvalueRef::bind(&mut __tmp_19),
                        )
                    })
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .0) == (7))
        )
    };
    object!(more, (CxxVector<(i32, libc::c_char)>), |more| {
        Constructor::construct(
            (more),
            ((&mut (CxxInitializerList::new(
                (&mut ([((2), ('b' as libc::c_char)), ((5), ('z' as libc::c_char))])
                    as *const (i32, libc::c_char)),
                2,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_20: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_20 = (more).begin());
            temporary!(__tmp_21 = (more).end());
            map_insert_19(
                LvalueRef::bind(&mut m),
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
            )
        })
    };
    {
        temporary!(__tmp_23: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_22: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_22 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_23 = [((3), ('c' as libc::c_char)), ((4), ('d' as libc::c_char)),]
                    ) as *const (i32, libc::c_char)),
                    2
                )
            );
            map_insert_20(
                LvalueRef::bind(&mut m),
                ParameterObject::bind(&mut __tmp_22),
            )
        })
    };
    {
        temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((*temporary!(__tmp_24, text_8(&raw mut __tmp_24, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    (c"1a2b3c4d5e7g".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"1a2b3c4d5e7g".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            })
        )
    };
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_27: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_25: (BidirectionalIterator<(i32, libc::c_char)>, bool) = ZeroInitialization::zero_init());
        assert!(
            ((!((*temporary!(
                __tmp_25,
                ({
                    temporary!(__tmp_26 = 1);
                    temporary!(__tmp_27 = ('A' as libc::c_char));
                    map_insert_or_assign_21(
                        &raw mut __tmp_25,
                        LvalueRef::bind(&mut m),
                        RvalueRef::bind(&mut __tmp_26),
                        RvalueRef::bind(&mut __tmp_27),
                    )
                })
            ))
            .1)) && ((((*(m).get((&1)).expect("out of range!")).1) as i32)
                == (('A' as libc::c_char) as i32)))
        )
    };
    {
        temporary!(__tmp_29: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_30: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_28: (BidirectionalIterator<(i32, libc::c_char)>, bool) = ZeroInitialization::zero_init());
        temporary!(__tmp_32: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_33: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_31: (BidirectionalIterator<(i32, libc::c_char)>, bool) = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(
                __tmp_28,
                ({
                    temporary!(__tmp_29 = 6);
                    temporary!(__tmp_30 = ('f' as libc::c_char));
                    map_insert_or_assign_21(
                        &raw mut __tmp_28,
                        LvalueRef::bind(&mut m),
                        RvalueRef::bind(&mut __tmp_29),
                        RvalueRef::bind(&mut __tmp_30),
                    )
                })
            ))
            .1) && (!((*temporary!(
                __tmp_31,
                ({
                    temporary!(__tmp_32 = 6);
                    temporary!(__tmp_33 = ('x' as libc::c_char));
                    map_try_emplace_22(
                        &raw mut __tmp_31,
                        LvalueRef::bind(&mut m),
                        RvalueRef::bind(&mut __tmp_32),
                        RvalueRef::bind(&mut __tmp_33),
                    )
                })
            ))
            .1)))
        )
    };
}
pub unsafe fn lookup_23() {
    object!(m, (Map<i32, (i32, libc::c_char)>), |m| {
        temporary!(__tmp_35: [ (i32, libc::c_char) ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_34: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_37: CxxAllocator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_34 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_35 = [
                            ((1), ('a' as libc::c_char)),
                            ((3), ('c' as libc::c_char)),
                            ((5), ('e' as libc::c_char)),
                        ]
                    ) as *const (i32, libc::c_char)),
                    3
                )
            );
            temporary!(__tmp_36 = <std_less_int_>::default());
            temporary!(__tmp_37 = CxxAllocator::zero_init());
            map_construct_10(
                m,
                ParameterObject::bind(&mut __tmp_34),
                LvalueRef::bind(&mut __tmp_36),
                LvalueRef::bind(&mut __tmp_37),
            )
        })
    });
    let constant: *const Map<i32, (i32, libc::c_char)> = &m;
    {
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
        assert!(
            ((({
                temporary!(__tmp_38 = 3);
                map_count_24(LvalueRef::bind(&m), LvalueRef::bind(&mut __tmp_38))
            }) == (1_usize))
                && (({
                    temporary!(__tmp_39 = 4);
                    map_count_24(LvalueRef::bind(&m), LvalueRef::bind(&mut __tmp_39))
                }) == (0_usize)))
        )
    };
    {
        temporary!(__tmp_40: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        assert!(
            ((((*Indirection::indirection(
                (temporary!(__tmp_40 = (m).lower_bound((&3)))).bind_lvalue_const()
            )
            .as_ptr())
            .0) == (3))
                && (((*Indirection::indirection(
                    (temporary!(__tmp_41 = (m).upper_bound((&3)))).bind_lvalue_const()
                )
                .as_ptr())
                .0) == (5)))
        )
    };
    {
        temporary!(__tmp_42: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        assert!(
            (((*Indirection::indirection(
                (temporary!(__tmp_42 = (*constant).lower_bound((&4)))).bind_lvalue_const()
            )
            .as_ptr())
            .0) == (5))
        )
    };
    assert!(
        (Cpp17EqualityComparable::is_equal(
            (&mut ((*constant).upper_bound((&5)))).bind_lvalue_const(),
            (&mut ((*constant).end())).bind_lvalue_const()
        ))
    );
    object!(
        range,
        (
            (
                BidirectionalIterator<(i32, libc::c_char)>,
                BidirectionalIterator<(i32, libc::c_char)>
            )
        ),
        |range| {
            temporary!(__tmp_43: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_43 = 3);
                map_equal_range_25(
                    range,
                    LvalueRef::bind(&mut m),
                    LvalueRef::bind(&mut __tmp_43),
                )
            })
        }
    );
    {
        temporary!(__tmp_44: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_44,
                    Constructor::construct(
                        (&raw mut __tmp_44),
                        ((&mut (range).0).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_45,
                    Constructor::construct(
                        (&raw mut __tmp_45),
                        ((&mut (range).1).bind_lvalue_const(),)
                    )
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_44),
                    ParameterObject::bind(&mut __tmp_45),
                )
            }) == (1_isize))
        )
    };
    (*Indirection::indirection((&mut (range).0).bind_lvalue_const()).as_ptr()).1 =
        ('C' as libc::c_char);
    {
        temporary!(__tmp_46: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_47: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_48: std_less_int_ = ZeroInitialization::zero_init());
        assert!(
            ((((*(m).subscript_move((&mut (3)), || (0 as libc::c_char))) as i32)
                == (('C' as libc::c_char) as i32))
                && ({
                    temporary!(__tmp_46 = 1);
                    temporary!(__tmp_47 = 2);
                    std_less_int_::operator_call(
                        LvalueRef::bind(
                            &(*(temporary!(__tmp_48 = map_key_comp_27(LvalueRef::bind(&m),)))),
                        ),
                        LvalueRef::bind(&mut __tmp_46),
                        LvalueRef::bind(&mut __tmp_47),
                    )
                }))
        )
    };
}
pub unsafe fn erase_28() {
    object!(m, (Map<i32, (i32, libc::c_char)>), |m| {
        temporary!(__tmp_50: [ (i32, libc::c_char) ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_49: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_52: CxxAllocator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_49 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_50 = [
                            ((1), ('a' as libc::c_char)),
                            ((2), ('b' as libc::c_char)),
                            ((3), ('c' as libc::c_char)),
                            ((4), ('d' as libc::c_char)),
                        ]
                    ) as *const (i32, libc::c_char)),
                    4
                )
            );
            temporary!(__tmp_51 = <std_less_int_>::default());
            temporary!(__tmp_52 = CxxAllocator::zero_init());
            map_construct_10(
                m,
                ParameterObject::bind(&mut __tmp_49),
                LvalueRef::bind(&mut __tmp_51),
                LvalueRef::bind(&mut __tmp_52),
            )
        })
    });
    {
        temporary!(__tmp_54: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            ((((*Indirection::indirection(
                (temporary!(
                    __tmp_53,
                    ({
                        let _self_: *mut Map<i32, (i32, libc::c_char)> = &mut m;
                        temporary!(
                            __tmp_54,
                            Constructor::construct(
                                (&raw mut __tmp_54),
                                ((&mut ((m).begin())).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_55,
                            Constructor::construct(
                                (&raw mut __tmp_55),
                                ((&mut ((m).find((&3)))).bind_lvalue_const(),)
                            )
                        );
                        map_erase_29(
                            &raw mut __tmp_53,
                            LvalueRef::bind(_self_),
                            ParameterObject::bind(&mut __tmp_54),
                            ParameterObject::bind(&mut __tmp_55),
                        )
                    })
                ))
                .bind_lvalue_const()
            )
            .as_ptr())
            .0) == (3))
                && ((*temporary!(__tmp_56, text_8(&raw mut __tmp_56, LvalueRef::bind(&m),))) == {
                    std::slice::from_raw_parts(
                        (c"3c4d".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"3c4d".as_ptr()).add(i) != 0)
                            .count()
                            + 1,
                    )
                    .to_vec()
                }))
        )
    };
    object!(other, (Map<i32, (i32, libc::c_char)>), |other| {
        temporary!(__tmp_58: [ (i32, libc::c_char) ; 1] = ZeroInitialization::zero_init());
        temporary!(__tmp_57: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_60: CxxAllocator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_57 = CxxInitializerList::new(
                    (temporary!(__tmp_58 = [((9), ('i' as libc::c_char)),])
                        as *const (i32, libc::c_char)),
                    1
                )
            );
            temporary!(__tmp_59 = <std_less_int_>::default());
            temporary!(__tmp_60 = CxxAllocator::zero_init());
            map_construct_10(
                other,
                ParameterObject::bind(&mut __tmp_57),
                LvalueRef::bind(&mut __tmp_59),
                LvalueRef::bind(&mut __tmp_60),
            )
        })
    });
    map_swap_30(LvalueRef::bind(&mut m), LvalueRef::bind(&mut other));
    {
        temporary!(__tmp_61: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: Vec<libc::c_char> = ZeroInitialization::zero_init());
        assert!(
            (((*temporary!(__tmp_61, text_8(&raw mut __tmp_61, LvalueRef::bind(&m),))) == {
                std::slice::from_raw_parts(
                    (c"9i".as_ptr()),
                    (0..).take_while(|&i| *(c"9i".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((*temporary!(
                __tmp_62,
                text_8(&raw mut __tmp_62, LvalueRef::bind(&other),)
            )) == {
                std::slice::from_raw_parts(
                    (c"3c4d".as_ptr()),
                    (0..)
                        .take_while(|&i| *(c"3c4d".as_ptr()).add(i) != 0)
                        .count()
                        + 1,
                )
                .to_vec()
            }))
        )
    };
    map_clear_31(LvalueRef::bind(&mut m));
    assert!(
        ((map_empty_14(LvalueRef::bind(&m),))
            && (Cpp17EqualityComparable::is_equal(
                (&mut ((m).begin())).bind_lvalue_const(),
                (&mut ((m).end())).bind_lvalue_const()
            )))
    );
}
pub unsafe fn compare_32() {
    object!(a, (Map<i32, (i32, libc::c_char)>), |a| {
        temporary!(__tmp_64: [ (i32, libc::c_char) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_63: CxxInitializerList<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: std_less_int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_66: CxxAllocator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_63 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_64 = [((1), ('a' as libc::c_char)), ((2), ('b' as libc::c_char)),]
                    ) as *const (i32, libc::c_char)),
                    2
                )
            );
            temporary!(__tmp_65 = <std_less_int_>::default());
            temporary!(__tmp_66 = CxxAllocator::zero_init());
            map_construct_10(
                a,
                ParameterObject::bind(&mut __tmp_63),
                LvalueRef::bind(&mut __tmp_65),
                LvalueRef::bind(&mut __tmp_66),
            )
        })
    });
    object!(b, (Map<i32, (i32, libc::c_char)>), |b| {
        Constructor::construct((b), ((&raw const *(&mut a)).bind_lvalue_const(),))
    });
    assert!(
        ((({
            let _a: *const Map<i32, (i32, libc::c_char)> = &a;
            operator_eq_3(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && (!({
            let _a: *const Map<i32, (i32, libc::c_char)> = &a;
            operator_ne_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }))) && ({
            let _a: *const Map<i32, (i32, libc::c_char)> = &a;
            operator_le_7(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }))
    );
    (*(b).subscript_move((&mut (2)), || (0 as libc::c_char))) = ('c' as libc::c_char);
    assert!(
        ((({
            let _a: *const Map<i32, (i32, libc::c_char)> = &a;
            operator_ne_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) && ({
            let _a: *const Map<i32, (i32, libc::c_char)> = &a;
            operator_lt_5(LvalueRef::bind(_a), LvalueRef::bind(&b))
        })) && ({
            let _a: *const Map<i32, (i32, libc::c_char)> = &b;
            operator_gt_6(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }))
    );
}
pub unsafe fn reverse_33() {
    object!(m, (Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>), |m| {
        temporary!(__tmp_68: [ (Vec<libc::c_char>, i32) ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_67: CxxInitializerList<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: std_less_std_basic_string_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_70: CxxAllocator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_67 = CxxInitializerList::new(
                    (temporary!(
                        __tmp_68 = [
                            (
                                (std::slice::from_raw_parts(
                                    (c"a".as_ptr()),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()),
                                (1)
                            ),
                            (
                                (std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()),
                                (2)
                            ),
                            (
                                (std::slice::from_raw_parts(
                                    (c"c".as_ptr()),
                                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()),
                                (3)
                            ),
                        ]
                    ) as *const (Vec<libc::c_char>, i32)),
                    3
                )
            );
            temporary!(__tmp_69 = <std_less_std_basic_string_char__>::default());
            temporary!(__tmp_70 = CxxAllocator::zero_init());
            map_construct_34(
                m,
                ParameterObject::bind(&mut __tmp_67),
                LvalueRef::bind(&mut __tmp_69),
                LvalueRef::bind(&mut __tmp_70),
            )
        })
    });
    let mut keys: Vec<libc::c_char> = vec![0];
    let _dtor_keys = DestroyGuard::new(&raw mut keys);
    {
        let mut it : std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ = map_rbegin_35 ( LvalueRef ::bind ( & mut m ) , ) ;
        'loop_: while {
            temporary!(__tmp_71: std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ = ZeroInitialization::zero_init());
            ({
                let _a: *const std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___  = & it ;
                temporary!(__tmp_71 = map_rend_36(LvalueRef::bind(&mut m),));
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_71))
            })
        } {
            'for_body: {
                {
                    (keys ).append_chars(((( * std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).0 ).chars());
                };
                (( * std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(&raw const it ) , ) ) ).1 *= 2 ;
            }
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ :: operator_inc_8 ( LvalueRef::bind(&raw mut it ) , ) ;
        }
    }
    {
        temporary!(__tmp_72: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_73: std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ = ZeroInitialization::zero_init());
        assert!((( ( (keys ) == { std::slice::from_raw_parts((c"cba" .as_ptr() ), (0..).take_while(|&i| *(c"cba" .as_ptr() ).add(i) != 0).count() + 1).to_vec() } ) && ( ( ( ((*(m ).subscript_move((temporary!(__tmp_72 = std::slice::from_raw_parts((c"c" .as_ptr() ), (0..).take_while(|&i| *(c"c" .as_ptr() ).add(i) != 0).count() + 1).to_vec() )), || 0_i32))) ) == ( 6 ) ) ) ) && ( ( ( (( * std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___ :: operator_arrow ( LvalueRef::bind(& ( * (temporary!(__tmp_73 = map_crbegin_37 ( LvalueRef ::bind ( & m ) , ) ) ) ) ) , ) ) ).1 ) == ( 6 ) ) ) ))
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    construct_9();
    insert_13();
    lookup_23();
    erase_28();
    compare_32();
    reverse_33();
    return 0;
}
pub unsafe fn distance_between_38(
    first: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    last: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    mut _a2: InputIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let last = (last.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            n.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn distance_26(
    first: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    last: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
) -> isize {
    let first = (first.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let last = (last.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    return {
        temporary!(__tmp_74: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_74,
                Constructor::construct((&raw mut __tmp_74), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_75,
                Constructor::construct((&raw mut __tmp_75), ((last).bind_lvalue_const(),))
            );
            distance_between_38(
                ParameterObject::bind(&mut __tmp_74),
                ParameterObject::bind(&mut __tmp_75),
                InputIteratorTag,
            )
        })
    };
}
pub unsafe fn map_construct_10(
    __return: *mut Map<i32, (i32, libc::c_char)>,
    list: ParameterObject<CxxInitializerList<(i32, libc::c_char)>>,
    _a1: LvalueRef<Const<std_less_int_>>,
    _a2: LvalueRef<Const<CxxAllocator<(i32, libc::c_char)>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>);
    let _a1 = (_a1.as_ptr() as *const std_less_int_);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<(i32, libc::c_char)>);
    let mut map: Map<i32, (i32, libc::c_char)> = Map::new();
    let _dtor_map = DestroyGuard::new(&raw mut map);
    {
        let mut __begin0: *const (i32, libc::c_char) = (*list).begin();
        let mut __end0: *const (i32, libc::c_char) = (*list).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *const (i32, libc::c_char) = &(*__begin0);
            {
                let mut __v: (BidirectionalIterator<(i32, libc::c_char)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_39(
                    &raw mut __v,
                    LvalueRef::bind(&mut map),
                    LvalueRef::bind(value),
                );
            };
        }
    }
    Constructor::construct((__return), ((&raw mut (map)).bind_rvalue(),));
    return;
}
pub unsafe fn map_construct_34(
    __return: *mut Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>,
    list: ParameterObject<CxxInitializerList<(Vec<libc::c_char>, i32)>>,
    _a1: LvalueRef<Const<std_less_std_basic_string_char__>>,
    _a2: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<(Vec<libc::c_char>, i32)>);
    let _a1 = (_a1.as_ptr() as *const std_less_std_basic_string_char__);
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>);
    let mut map: Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)> = Map::new();
    let _dtor_map = DestroyGuard::new(&raw mut map);
    {
        let mut __begin0: *const (Vec<libc::c_char>, i32) = (*list).begin();
        let mut __end0: *const (Vec<libc::c_char>, i32) = (*list).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let value: *const (Vec<libc::c_char>, i32) = &(*__begin0);
            {
                let mut __v: (BidirectionalIterator<(Vec<libc::c_char>, i32)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_40(
                    &raw mut __v,
                    LvalueRef::bind(&mut map),
                    LvalueRef::bind(value),
                );
            };
        }
    }
    Constructor::construct((__return), ((&raw mut (map)).bind_rvalue(),));
    return;
}
pub unsafe fn map_construct_11(
    __return: *mut Map<i32, (i32, libc::c_char)>,
    first: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    last: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
) {
    let first = (first.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let last = (last.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let mut map: Map<i32, (i32, libc::c_char)> = Map::new();
    let _dtor_map = DestroyGuard::new(&raw mut map);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __v: (BidirectionalIterator<(i32, libc::c_char)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_15(
                    &raw mut __v,
                    LvalueRef::bind(&mut map),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut (i32, libc::c_char))),
                    ),
                );
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((&raw mut (map)).bind_rvalue(),));
    return;
}
pub unsafe fn map_operator_Equal_12(
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    list: ParameterObject<CxxInitializerList<(i32, libc::c_char)>>,
) -> LvalueRef<Map<i32, (i32, libc::c_char)>> {
    let list = (list.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>);
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    map_clear_31(LvalueRef::bind(self_));
    ({
        let _first: *const (i32, libc::c_char) = (*list).begin();
        let _last: *const (i32, libc::c_char) = (*list).end();
        map_insert_41(LvalueRef::bind(self_), _first, _last)
    });
    return LvalueRef::bind(self_);
}
pub unsafe fn map_rbegin_35(
    self_: LvalueRef<Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>>,
) -> std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    let self_ = (self_.as_ptr() as *mut Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>);
    {
        temporary!(__tmp_76: BidirectionalIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___  = ZeroInitialization::zero_init();
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_76 = (( * self_ ) ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn map_crbegin_37(
    self_: LvalueRef<Const<Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>>>,
) -> std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___
{
    let self_ = (self_.as_ptr() as *const Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>);
    {
        temporary!(__tmp_77: BidirectionalIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___  = ZeroInitialization::zero_init();
            std_reverse_iterator_std__Rb_tree_const_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_77 = (( * self_ ) ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn map_rend_36(
    self_: LvalueRef<Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>>,
) -> std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___ {
    let self_ = (self_.as_ptr() as *mut Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>);
    {
        temporary!(__tmp_78: BidirectionalIterator<(Vec<libc::c_char>, i32)> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___  = ZeroInitialization::zero_init();
            std_reverse_iterator_std__Rb_tree_iterator_std_pair_const_std_basic_string_char___int___::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_78 = (( * self_ ) ).begin() )) ) ;
            __v
        };
    };
}
pub unsafe fn map_cend_42(
    __return: *mut BidirectionalIterator<(i32, libc::c_char)>,
    self_: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) {
    let self_ = (self_.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    __return.write((*self_).end());
    return;
}
pub unsafe fn map_empty_14(self_: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>) -> bool {
    let self_ = (self_.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return (((*self_).len()) == (0_usize));
}
pub unsafe fn map_insert_39(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    value: LvalueRef<Const<(i32, libc::c_char)>>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *const (i32, libc::c_char));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, libc::c_char),
        CxxAllocator<(i32, libc::c_char)>,
        _,
        _,
    >((((*value).0), ((*value).1)))));
    return;
}
pub unsafe fn map_insert_40(
    __return: *mut (BidirectionalIterator<(Vec<libc::c_char>, i32)>, bool),
    self_: LvalueRef<Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>>,
    value: LvalueRef<Const<(Vec<libc::c_char>, i32)>>,
) {
    let self_ = (self_.as_ptr() as *mut Map<Vec<libc::c_char>, (Vec<libc::c_char>, i32)>);
    let value = (value.as_ptr() as *const (Vec<libc::c_char>, i32));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (Vec<libc::c_char>, i32),
        CxxAllocator<(Vec<libc::c_char>, i32)>,
        _,
        _,
    >((
        <LvalueRef<Const<Vec<libc::c_char>>>>::bind(&(*value).0),
        <LvalueRef<Const<i32>>>::bind(&(*value).1),
    ))));
    return;
}
pub unsafe fn map_insert_16(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    value: RvalueRef<(i32, libc::c_char)>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *mut (i32, libc::c_char));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, libc::c_char),
        CxxAllocator<(i32, libc::c_char)>,
        _,
        _,
    >((
        <LvalueRef<Const<i32>>>::bind(&(*value).0),
        <RvalueRef<libc::c_char>>::bind(&mut (*value).1),
    ))));
    return;
}
pub unsafe fn map_insert_15(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    value: LvalueRef<(i32, libc::c_char)>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *mut (i32, libc::c_char));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, libc::c_char),
        CxxAllocator<(i32, libc::c_char)>,
        _,
        _,
    >({
        let mut __v: (i32, libc::c_char) = ZeroInitialization::zero_init();
        Constructor::construct((&raw mut __v), ((value).bind_lvalue_const(),));
        __v
    })));
    return;
}
pub unsafe fn map_insert_17(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    value: RvalueRef<(i32, libc::c_char)>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *mut (i32, libc::c_char));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, libc::c_char),
        CxxAllocator<(i32, libc::c_char)>,
        _,
        _,
    >((<RvalueRef<(i32, libc::c_char)>>::bind(value),))));
    return;
}
pub unsafe fn map_insert_43(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    value: LvalueRef<(i32, libc::c_char)>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *mut (i32, libc::c_char));
    __return.write((*self_).emplace(map_emplace_constructed::<
        (i32, libc::c_char),
        CxxAllocator<(i32, libc::c_char)>,
        _,
        _,
    >((<LvalueRef<(i32, libc::c_char)>>::bind(value),))));
    return;
}
pub unsafe fn map_insert_18(
    __return: *mut BidirectionalIterator<(i32, libc::c_char)>,
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    hint: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    value: RvalueRef<(i32, libc::c_char)>,
) {
    let hint = (hint.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let value = (value.as_ptr() as *mut (i32, libc::c_char));
    {
        temporary!(__tmp_79: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
        {
            let _ = (temporary!(
                __tmp_79,
                Constructor::construct((&raw mut __tmp_79), ((hint).bind_lvalue_const(),))
            ))
            .bind_parameter_object();
            (__return).write(
                (*self_)
                    .emplace(map_emplace_constructed::<
                        (i32, libc::c_char),
                        CxxAllocator<(i32, libc::c_char)>,
                        _,
                        _,
                    >((
                        <LvalueRef<Const<i32>>>::bind(&(*value).0),
                        <RvalueRef<libc::c_char>>::bind(&mut (*value).1),
                    )))
                    .0,
            )
        }
    };
    return;
}
pub unsafe fn map_insert_19(
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    first: ParameterObject<RandomAccessIterator<(i32, libc::c_char)>>,
    last: ParameterObject<RandomAccessIterator<(i32, libc::c_char)>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, libc::c_char)>);
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __v: (BidirectionalIterator<(i32, libc::c_char)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_43(
                    &raw mut __v,
                    LvalueRef::bind(self_),
                    LvalueRef::bind(
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut (i32, libc::c_char))),
                    ),
                );
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn map_insert_41(
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    mut first: *const (i32, libc::c_char),
    mut last: *const (i32, libc::c_char),
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    'loop_: while ((first) != (last)) {
        'for_body: {
            {
                let mut __v: (BidirectionalIterator<(i32, libc::c_char)>, bool) =
                    ZeroInitialization::zero_init();
                map_insert_39(
                    &raw mut __v,
                    LvalueRef::bind(self_),
                    LvalueRef::bind(&(*first)),
                );
            };
        }
        first.prefix_inc();
    }
}
pub unsafe fn map_insert_20(
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    list: ParameterObject<CxxInitializerList<(i32, libc::c_char)>>,
) {
    let list = (list.as_ptr() as *mut CxxInitializerList<(i32, libc::c_char)>);
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    ({
        let _first: *const (i32, libc::c_char) = (*list).begin();
        let _last: *const (i32, libc::c_char) = (*list).end();
        map_insert_41(LvalueRef::bind(self_), _first, _last)
    });
}
pub unsafe fn map_insert_or_assign_21(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    key: RvalueRef<i32>,
    value: RvalueRef<libc::c_char>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let key = (key.as_ptr() as *mut i32);
    let value = (value.as_ptr() as *mut libc::c_char);
    let mut position: BidirectionalIterator<(i32, libc::c_char)> = (*self_).find((&(*key)));
    if Cpp17EqualityComparable::is_equal(
        (&mut position).bind_lvalue_const(),
        (&mut ((*self_).end())).bind_lvalue_const(),
    ) {
        __return.write((*self_).emplace(map_emplace_constructed::<
            (i32, libc::c_char),
            CxxAllocator<(i32, libc::c_char)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(key),
            <RvalueRef<libc::c_char>>::bind(value),
        ))));
        return;
    }
    (*Indirection::indirection((&mut position).bind_lvalue_const()).as_ptr()).1 = (*value);
    __return.write((((position).clone()), (false)));
    return;
}
pub unsafe fn map_try_emplace_22(
    __return: *mut (BidirectionalIterator<(i32, libc::c_char)>, bool),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    key: RvalueRef<i32>,
    args: RvalueRef<libc::c_char>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let key = (key.as_ptr() as *mut i32);
    let args = (args.as_ptr() as *mut libc::c_char);
    let mut position: BidirectionalIterator<(i32, libc::c_char)> = (*self_).find((&(*key)));
    if NotEqualComparable::is_not_equal(
        (&mut position).bind_lvalue_const(),
        (&mut ((*self_).end())).bind_lvalue_const(),
    ) {
        __return.write((((position).clone()), (false)));
        return;
    }
    __return.write({
        temporary!(__tmp_80: libc::c_char = ZeroInitialization::zero_init());
        (*self_).emplace(map_emplace_constructed::<
            (i32, libc::c_char),
            CxxAllocator<(i32, libc::c_char)>,
            _,
            _,
        >((
            <RvalueRef<i32>>::bind(key),
            <RvalueRef<libc::c_char>>::bind(temporary!(__tmp_80 = (*args))),
        )))
    });
    return;
}
pub unsafe fn map_erase_29(
    __return: *mut BidirectionalIterator<(i32, libc::c_char)>,
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    first: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
    last: ParameterObject<BidirectionalIterator<(i32, libc::c_char)>>,
) {
    let first = (first.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let last = (last.as_ptr() as *mut BidirectionalIterator<(i32, libc::c_char)>);
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        {
            temporary!(__tmp_82: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            temporary!(__tmp_81: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (first).bind_lvalue(),
                (temporary!(
                    __tmp_81,
                    Constructor::construct(
                        (&raw mut __tmp_81),
                        ((&mut ((*self_).erase(
                            &*(temporary!(
                                __tmp_82,
                                Constructor::construct(
                                    (&raw mut __tmp_82),
                                    ((first).bind_lvalue_const(),)
                                )
                            ))
                            .bind_parameter_object()
                            .as_ptr()
                        )))
                            .bind_lvalue_const(),)
                    )
                ))
                .bind_rvalue(),
            )
            .as_ptr()
        };
    }
    __return .write ( if { temporary!(__tmp_83: BidirectionalIterator<(i32, libc::c_char)> = ZeroInitialization::zero_init());Cpp17EqualityComparable::is_equal((first ).bind_lvalue_const(), (temporary!(__tmp_83, map_cend_42 ( &raw mut __tmp_83 , LvalueRef ::bind ( self_ ) , ) )).bind_lvalue_const()) } { (( * self_ ) ).end() } else { (( * self_ ) ).find((&(( * Indirection::indirection((first ).bind_lvalue_const()).as_ptr() ) ).0 )) } ) ;
    return;
}
pub unsafe fn map_clear_31(self_: LvalueRef<Map<i32, (i32, libc::c_char)>>) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    'loop_: while !(map_empty_14(LvalueRef::bind(self_))) {
        (*self_).erase(&*(&mut ((*self_).begin())).bind_parameter_object().as_ptr());
    }
}
pub unsafe fn map_swap_30(
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    other: LvalueRef<Map<i32, (i32, libc::c_char)>>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let other = (other.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn map_count_24(
    self_: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
    key: LvalueRef<Const<i32>>,
) -> usize {
    let self_ = (self_.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    let key = (key.as_ptr() as *const i32);
    return (if Cpp17EqualityComparable::is_equal(
        (&mut ((*self_).find((&(*key))))).bind_lvalue_const(),
        (&mut ((*self_).end())).bind_lvalue_const(),
    ) {
        0
    } else {
        1
    } as usize);
}
pub unsafe fn map_equal_range_25(
    __return: *mut (
        BidirectionalIterator<(i32, libc::c_char)>,
        BidirectionalIterator<(i32, libc::c_char)>,
    ),
    self_: LvalueRef<Map<i32, (i32, libc::c_char)>>,
    key: LvalueRef<Const<i32>>,
) {
    let self_ = (self_.as_ptr() as *mut Map<i32, (i32, libc::c_char)>);
    let key = (key.as_ptr() as *const i32);
    __return.write((
        ((*self_).lower_bound((&(*key)))),
        ((*self_).upper_bound((&(*key)))),
    ));
    return;
}
pub unsafe fn map_key_comp_27(
    _a0: LvalueRef<Const<Map<i32, (i32, libc::c_char)>>>,
) -> std_less_int_ {
    let _a0 = (_a0.as_ptr() as *const Map<i32, (i32, libc::c_char)>);
    return <std_less_int_>::default();
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(Vec<libc::c_char>, i32)>,
        (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>),
        OrphanRuleMarker,
    > for (Vec<libc::c_char>, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
        p: *mut (Vec<libc::c_char>, i32),
        __args: (LvalueRef<Const<Vec<libc::c_char>>>, LvalueRef<Const<i32>>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>);
        let args_2 = (args_2.as_ptr() as *const Vec<libc::c_char>);
        let args_3 = (args_3.as_ptr() as *const i32);
        &({
            let __p: *mut (Vec<libc::c_char>, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((((*args_2).clone()), (*args_3)));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, libc::c_char)>,
        (LvalueRef<Const<i32>>, RvalueRef<libc::c_char>),
        OrphanRuleMarker,
    > for (i32, libc::c_char)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
        p: *mut (i32, libc::c_char),
        __args: (LvalueRef<Const<i32>>, RvalueRef<libc::c_char>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
        let args_2 = (args_2.as_ptr() as *const i32);
        let args_3 = (args_3.as_ptr() as *mut libc::c_char);
        &({
            let __p: *mut (i32, libc::c_char) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, libc::c_char)>,
        (RvalueRef<(i32, libc::c_char)>,),
        OrphanRuleMarker,
    > for (i32, libc::c_char)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
        p: *mut (i32, libc::c_char),
        __args: (RvalueRef<(i32, libc::c_char)>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        &({
            let __p: *mut (i32, libc::c_char) = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ((args).bind_rvalue(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, libc::c_char)>,
        (LvalueRef<(i32, libc::c_char)>,),
        OrphanRuleMarker,
    > for (i32, libc::c_char)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
        p: *mut (i32, libc::c_char),
        __args: (LvalueRef<(i32, libc::c_char)>,),
    ) {
        let (args,) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
        let args = (args.as_ptr() as *mut (i32, libc::c_char));
        &({
            let __p: *mut (i32, libc::c_char) = (p as *mut ::libc::c_void).cast();
            Constructor::construct((__p), ((args).bind_lvalue_const(),));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, libc::c_char)>,
        (RvalueRef<i32>, RvalueRef<libc::c_char>),
        OrphanRuleMarker,
    > for (i32, libc::c_char)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, libc::c_char)>>,
        p: *mut (i32, libc::c_char),
        __args: (RvalueRef<i32>, RvalueRef<libc::c_char>),
    ) {
        let (args_2, args_3) = __args;
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, libc::c_char)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut libc::c_char);
        &({
            let __p: *mut (i32, libc::c_char) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
