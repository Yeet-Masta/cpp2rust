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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn __cpp2rust_equal_0(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((a ).clone()) , ) } ) )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((b ).clone()) , ) } ) )) ;
    'loop_: while {
        temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        }))
    } {
        if ! ( ( (&(*(( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) ) == (&(*(( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast().upgrade().deref()) ) ) ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return {
        temporary!(__tmp_2: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_equal_2(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_17(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_17(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        }))
    } {
        if !((({
            std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(i.as_pointer()))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_three_way_4(
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return StrongOrdering::from(
            (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_three_way_5(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_compare_6(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((a ).clone()) , ) } ) )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((b ).clone()) , ) } ) )) ;
    'loop_: while {
        temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((b ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_4 ( LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).const_cast() ) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) } ) ).const_cast() ) , )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return if {
        temporary!(__tmp_10: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_10 = Rc::new(RefCell::new(
                    ({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((a ).clone()) , )
                    })
                ))
            );
            operator_eq_1(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_10.as_pointer()),
            )
        })
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_11: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_11 = Rc::new(RefCell::new(
                        ({
                            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((b ).clone()) , )
                        })
                    ))
                );
                operator_eq_1(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            })
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
}
pub fn __cpp2rust_compare_7(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_17(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_list_int__std_allocator_int__::begin_17(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_12: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_12 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_12.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_13 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_13.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_three_way_5(
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(i.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_int__true_::operator_deref(
                                LvalueRef::bind(j.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return if {
        temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new(
                    ({ std_list_int__std_allocator_int__::end_20(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_3(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_14.as_pointer()),
            )
        })
    } {
        (*libcc2rs::strong_ordering_greater().upgrade().deref())
    } else {
        if {
            temporary!(__tmp_15: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_15 = Rc::new(RefCell::new(
                        ({
                            std_list_int__std_allocator_int__::end_20(LvalueRef::bind((b).clone()))
                        })
                    ))
                );
                operator_eq_3(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_15.as_pointer()),
                )
            })
        } {
            (*libcc2rs::strong_ordering_less().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equal().upgrade().deref())
        }
    };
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . __slots_ .clone()) , ( this .with(|__s| __s . __position_ ) & this .with(|__s| __s . __mask_ ) ) ) .read() ) ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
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
}
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_5(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, ) { let values = values.as_pointer(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this.clone()) , ({ ((*values.upgrade().deref()) ).begin() }) , ({ ((*values.upgrade().deref()) ).end() }) , ) } ) ;
} pub  fn constructor_6(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} pub  fn constructor_7(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(other.with(|__s| __s . slots_ .clone()) ); field!(this, capacity_).write(other.with(|__s| __s . capacity_ ) ); field!(this, first_).write(other.with(|__s| __s . first_ ) ); field!(this, size_).write(other.with(|__s| __s . size_ ) ); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_17 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) } ) ;
} pub fn end_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . size_ ) , ) } ) ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return this .with(|__s| __s . size_ ) ;
} pub fn operator_index_34 ( this: LvalueRef<Self> , mut i : usize , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( i ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ) ;
} pub fn push_back_42 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) , { Ptr::alloc( (((*value.upgrade().deref()) ) ).clone() )  } , ) } ) ;
} pub fn pop_back ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
{ let __p = ( elem!(this .with(|__s| __s . slots_ .clone()) , ( ( ( this .with(|__s| __s . first_ ) ) . wrapping_add ( this .with(|__s| __s . size_ ) ) ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let __p = ( elem!(this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . first_ ) & ( ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) ) ) ) .read() ) ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while ( this .with(|__s| __s . size_ ) > 0_usize ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) } ) ;
} } pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), this .with(|__s| __s . slots_ .clone()) , ( this .with(|__s| __s . capacity_ ) ) . wrapping_sub ( 1_usize ) , ( this .with(|__s| __s . first_ ) ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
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
} pub fn assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
let mut assigned : usize = 0_usize ;
;
;
'loop_: while ( ( assigned < this .with(|__s| __s . size_ ) ) ) && ( ! ( ( { operator_eq_1 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) ) { match ((( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ :: operator_index_34 ( LvalueRef::bind((( this ) ).clone()) , assigned , ) } ) ).as_pointer() , (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ,) { (__tmp_16, __tmp_17,) => { {__tmp_16 .write( ({ ((*__tmp_17.upgrade().deref()) ).clone() }) ) ;
} } } ;
assigned . prefix_inc () ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} 'loop_: while ( this .with(|__s| __s . size_ ) > assigned ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_back ( LvalueRef::bind(this.clone()) , ) } ) ;
} ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , ) } ) ;
} fn __append_63_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while ({ (first ).clone() } != { (last ).clone() }) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_42 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) } ) ;
first . prefix_inc () ;
} } fn __append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! ( ( { operator_eq_1 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) } ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_42 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (( { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) } ) ).const_cast() ) , ) } ) ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
this .with(|__s| __s . slots_ .clone()) .delete() ;
} }
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.const_cast(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this.clone()) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_17 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if ( this != ( other ) ) { ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) } ) ;
( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) } ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn operator_eq_8(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        ({
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((a ).clone()) , )
        })
    } == {
        ({
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((b ).clone()) , )
        })
    }) && ({
        __cpp2rust_equal_0(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_9(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_6(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_2_1(this: Ptr<Self>, mut tag: std___cpp2rust_elements_tag , first: Ptr< i8 > , rest: RvalueRef<i32 >, ) { let rest = rest.as_pointer(); std___cpp2rust_tuple_elements_1__int_::constructor_2_1(field_ptr!(this, __base), tag , RvalueRef::bind((rest ).clone() )) ;
field!(this, element).write({let mut __bytes = (first ).to_c_bytes(); __bytes.push(0); __bytes} ); } }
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0__1_ {}
thread_local!(
    pub static value_10: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{}
pub fn __cpp2rust_element_11(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_12(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_13(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_14(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
) -> LvalueRef<Const<i32>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ptr!(elements, element));
}
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: Ptr<i8>, values_1: RvalueRef<i32>) {
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , (values_0 ).clone() , RvalueRef::bind((values_1 ).clone() )) ;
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
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_21_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
    }
    fn __assign_19_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.const_cast();
        {
            match (
                ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .const_cast(),
            ) {
                (__tmp_18, __tmp_19) => {
                    __tmp_18.write(({ (*__tmp_19.upgrade().deref()).clone() }));
                }
            };
            let __rhs = (({
                __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .const_cast()
            .read());
            ({
                __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __assign_moved_20_class_std_basic_string_char__int_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            match (
                ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer(),
            ) {
                (__tmp_20, __tmp_21) => {
                    __tmp_20.write(__tmp_21.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                }
            };
            let __rhs = (({
                __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read());
            ({
                __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __swap_21_0_1(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        mut _a1: std___cpp2rust_indices_0__1_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            swap(
                (({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
                (({ __cpp2rust_element_11(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
            );
            swap(
                (({
                    __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
                (({
                    __cpp2rust_element_12(LvalueRef::bind(field_ptr!(
                        field_ptr!(other, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
            )
        };
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_19_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    ) -> LvalueRef<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>
    {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_20_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        });
        return LvalueRef::bind((this).clone());
    }
}
pub fn get_15(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_16(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_14(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
}
pub fn __cpp2rust_tuple_equal_17(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ((&(*({ get_15(LvalueRef::bind((a).clone())) })
            .const_cast()
            .upgrade()
            .deref()))
            == (&(*({ get_15(LvalueRef::bind((b).clone())) })
                .const_cast()
                .upgrade()
                .deref())))
            && ({
                __cpp2rust_tuple_equal_18(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_18(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({
            (({ get_16(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read())
        } == {
            (({ get_16(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read())
        }) && ({
            __cpp2rust_tuple_equal_19(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_19(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_eq_20(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_equal_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn __cpp2rust_element_order_21(
    a: LvalueRef<Const<Vec<i8>>>,
    b: LvalueRef<Const<Vec<i8>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return StrongOrdering::from(
            (*a.upgrade().deref()).compare_chars((*b.upgrade().deref()).chars()),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_element_order_22(
    a: LvalueRef<Const<i32>>,
    b: LvalueRef<Const<i32>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(a.read()), &(b.read())));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_23(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_element_order_21(
                    LvalueRef::bind(({ get_15(LvalueRef::bind((a).clone())) }).const_cast()),
                    LvalueRef::bind(({ get_15(LvalueRef::bind((b).clone())) }).const_cast()),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        return ({
            __cpp2rust_tuple_order_24(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_24(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
            ({
                __cpp2rust_element_order_22(
                    LvalueRef::bind(({ get_16(LvalueRef::bind((a).clone())) }).const_cast()),
                    LvalueRef::bind(({ get_16(LvalueRef::bind((b).clone())) }).const_cast()),
                )
            }),
        ));
        if !(libcc2rs::is_eq(({ (*order.borrow()) }))) {
            return (*order.borrow());
        }
        return ({
            __cpp2rust_tuple_order_25(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_25(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_26(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        __cpp2rust_tuple_order_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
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
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((args.read()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    fn upcast(__p: Ptr<std___cpp2rust_list_node_int_>) -> Ptr<std___cpp2rust_list_link> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    fn downcast(__p: Ptr<std___cpp2rust_list_link>) -> Ptr<std___cpp2rust_list_node_int_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        })
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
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
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (this.with(|__s| __s.__link_.clone())).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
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
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(
            this.with(|__s| __s.__link_.clone())
                .with(|__s| __s.next.clone()),
        );
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
pub fn operator_eq_27(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__link_.clone()) } == { b.with(|__s| __s.__link_.clone()) });
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn constructor_5(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = values.as_pointer();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_22: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_49_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_22 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::end_19(LvalueRef::bind(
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
    pub fn constructor_6(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
        {
            temporary!(__tmp_23: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_list_int__std_allocator_int__::insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_23 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_19 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ( { std_list_int__std_allocator_int__::begin_17 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_20 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            })
        };
    }
    pub fn constructor_7(this: Ptr<Self>, other: RvalueRef<std_list_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, end_).write(other.with(|__s| __s.end_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind((other).clone())) });
    }
    pub fn begin_16(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_17(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone())
                    .with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.end_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn erase_51(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = position.__link_.with(|__s| __s.next.clone());
        ({
            std_list_int__std_allocator_int__::__unlink(
                LvalueRef::bind(this.clone()),
                (position.__link_).clone(),
            )
        })
        .delete();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_52(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_3(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_25: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_24: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_24,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __tmp_24.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_25 = Rc::new(RefCell::new(
                                    ({
                                        std_list_int__std_allocator_int__::erase_51(
                                            LvalueRef::bind(this.clone()),
                                            { (*first.borrow()).clone() },
                                        )
                                    })
                                ))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> = this
            .with(|__s| __s.end_.clone())
            .with(|__s| __s.next.clone());
        'loop_: while ({ (link).clone() } != { this.with(|__s| __s.end_.clone()) }) {
            let mut next: Ptr<std___cpp2rust_list_link> = link.with(|__s| __s.next.clone());
            (link)
                .map_non_null(|__p| {
                    __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                        std___cpp2rust_list_node_int_,
                        __base
                    ))
                })
                .delete();
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    pub fn swap(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, end_)).bind_lvalue(),
            (field_ptr!(other, end_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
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
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(next.with(|__s| __s.previous.clone()));
        field!(next.with(|__s| __s.previous.clone()), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        field!(link.with(|__s| __s.previous.clone()), next)
            .write(link.with(|__s| __s.next.clone()));
        field!(link.with(|__s| __s.next.clone()), previous)
            .write(link.with(|__s| __s.previous.clone()));
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                std___cpp2rust_list_node_int_,
                __base
            ))
        });
    }
    pub fn assign_12_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(
            ({ std_list_int__std_allocator_int__::begin_16(LvalueRef::bind(this.clone())) }),
        ));
        'loop_: while {
            temporary!(__tmp_26: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        ({
                            std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this.clone()))
                        })
                    ))
                );
                operator_eq_27(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_26.as_pointer()),
                )
            })) && (!({
                operator_eq_3(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        } {
            let __rhs = (({
                std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read());
            ({
                std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if ({
            operator_eq_3(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_27: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::erase_52(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_27 = Rc::new(RefCell::new(
                                        ({
                                            std_list_int__std_allocator_int__::end_19(
                                                LvalueRef::bind(this.clone()),
                                            )
                                        })
                                    ))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_28: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    std_list_int__std_allocator_int__::insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_28 = Rc::new(RefCell::new(( { std_list_int__std_allocator_int__::end_19 ( LvalueRef::bind(this.clone()) , ) } ) ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ((*first.borrow()) ).clone()  } , { ((*last.borrow()) ).clone()  } , )
                })
            };
        }
    }
    pub fn insert_49_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        let __p = Ptr::alloc(
                            <std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init(),
                        );
                        std___cpp2rust_list_node_int_::constructor_1_1(
                            __p.clone(),
                            LvalueRef::bind((first).clone()),
                        );
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_49_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: std___cpp2rust_list_iterator_int__true_,
        last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> =
            position.__link_.with(|__s| __s.previous.clone());
        'loop_: while !({
            operator_eq_3(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        let __p = Ptr::alloc(
                            <std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init(),
                        );
                        std___cpp2rust_list_node_int_::constructor_1_1(
                            __p.clone(),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_int__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        );
                        __p
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            });
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                before.with(|__s| __s.next.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.end_.clone()).delete();
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if (this != (other)) {
            ({
                std_list_int__std_allocator_int__::assign_12_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , ( { std_list_int__std_allocator_int__::begin_17 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_list_int__std_allocator_int__::end_20 ( LvalueRef::bind((other ).clone()) , ) } ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({ std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            ({
                std_list_int__std_allocator_int__::swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_28(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_list_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) }) } == {
        ({ std_list_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) })
    }) && ({
        __cpp2rust_equal_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_29(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_compare_7(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
}
pub fn run_30(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<i32>), |x| CxxVector::construct(
        (x.clone()),
        (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_30 = {
                    ((match (
                        temporary!(__tmp_32, {
                            let __it = (temporary!(
                                __tmp_33 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_34 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <CxxVector<i32>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_32.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_31, __tmp_35) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_31).clone()).bind_lvalue_const(),
                                ((__tmp_35).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_30)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_37 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_38 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_31(
                        ParameterObject::bind(__tmp_37.as_pointer()),
                        ParameterObject::bind(__tmp_38.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_29, mut __tmp_36) => {
                __tmp_29.with_mut(|__v: &mut Stream| __v.put((__tmp_36)));
            }
        }
    };
    {
        temporary!(__tmp_43: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_40 = {
                    ((match (
                        temporary!(__tmp_42, {
                            let __it = (temporary!(
                                __tmp_43 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_44 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<CxxVector<i32>>, |__this| {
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
                                (__tmp_42.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_41, __tmp_45) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_41).clone()).bind_lvalue_const(),
                                ((__tmp_45).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_48,
                        ({
                            temporary!(
                                __tmp_49 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_50 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_32(
                                __tmp_48.as_pointer(),
                                ParameterObject::bind(__tmp_49.as_pointer()),
                                ParameterObject::bind(__tmp_50.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_47, __tmp_51) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_47).clone()).bind_lvalue_const(),
                            ((__tmp_51).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_39, mut __tmp_46) => {
                __tmp_39.with_mut(|__v: &mut Stream| __v.put((__tmp_46)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_55 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_55)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_54, mut __tmp_56) => {
                    __tmp_54.with_mut(|__v: &mut Stream| __v.put((__tmp_56)));
                    (__tmp_54).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_53, mut __tmp_57) => {
                __tmp_53.with_mut(|__v: &mut Stream| __v.put((__tmp_57)));
                (__tmp_53).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_52, mut __tmp_58) => {
            __tmp_52.with_mut(|__v: &mut Stream| __v.put((__tmp_58)));
        }
    };
    {
        temporary!(__tmp_59: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_59 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_60 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<i32>> {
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
        temporary!(__tmp_63: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_61,
                Constructor::construct(
                    (__tmp_61.as_pointer()),
                    ((temporary!(__tmp_62, {
                        let __it = (temporary!(
                            __tmp_63 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_64 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_62.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<CxxVector<i32>>, |__this| {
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
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <CxxVector<i32> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_62.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_65,
                Constructor::construct(
                    (__tmp_65.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_70: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_68 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_68)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_70 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_71 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_33(
                                ParameterObject::bind(__tmp_70.as_pointer()),
                                ParameterObject::bind(__tmp_71.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_67, mut __tmp_69) => {
                        __tmp_67.with_mut(|__v: &mut Stream| __v.put((__tmp_69)));
                        (__tmp_67).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_66, mut __tmp_72) => {
                    __tmp_66.with_mut(|__v: &mut Stream| __v.put((__tmp_72)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_34(v: ParameterObject<CxxVector<CxxVector<Vec<i8>>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<Vec<i8>>), |x| CxxVector::construct(
        (x.clone()),
        (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_77: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_74 = {
                    ((match (
                        temporary!(__tmp_76, {
                            let __it = (temporary!(
                                __tmp_77 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_78 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <CxxVector<Vec<i8>>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_76.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_75, __tmp_79) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_75).clone()).bind_lvalue_const(),
                                ((__tmp_79).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_74)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_81 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_82 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_35(
                        ParameterObject::bind(__tmp_81.as_pointer()),
                        ParameterObject::bind(__tmp_82.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_73, mut __tmp_80) => {
                __tmp_73.with_mut(|__v: &mut Stream| __v.put((__tmp_80)));
            }
        }
    };
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_94: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_84 = {
                    ((match (
                        temporary!(__tmp_86, {
                            let __it = (temporary!(
                                __tmp_87 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_88 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<CxxVector<Vec<i8>>>, |__this| {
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
                                (__tmp_86.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_85, __tmp_89) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_85).clone()).bind_lvalue_const(),
                                ((__tmp_89).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_84)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_92,
                        ({
                            temporary!(
                                __tmp_93 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_94 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_36(
                                __tmp_92.as_pointer(),
                                ParameterObject::bind(__tmp_93.as_pointer()),
                                ParameterObject::bind(__tmp_94.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_91, __tmp_95) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_91).clone()).bind_lvalue_const(),
                            ((__tmp_95).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_83, mut __tmp_90) => {
                __tmp_83.with_mut(|__v: &mut Stream| __v.put((__tmp_90)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_99 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_99)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_98, mut __tmp_100) => {
                    __tmp_98.with_mut(|__v: &mut Stream| __v.put((__tmp_100)));
                    (__tmp_98).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_97, mut __tmp_101) => {
                __tmp_97.with_mut(|__v: &mut Stream| __v.put((__tmp_101)));
                (__tmp_97).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_96, mut __tmp_102) => {
            __tmp_96.with_mut(|__v: &mut Stream| __v.put((__tmp_102)));
        }
    };
    {
        temporary!(__tmp_103: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_103 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_104 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<Vec<i8>>> {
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
        temporary!(__tmp_107: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_105,
                Constructor::construct(
                    (__tmp_105.as_pointer()),
                    ((temporary!(__tmp_106, {
                        let __it = (temporary!(
                            __tmp_107 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_108 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_106.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<CxxVector<Vec<i8>>>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
                            PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) {
                                if !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(
                                        __write.as_pointer().bind_lvalue_const(),
                                    ),
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <CxxVector<Vec<i8>> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_106.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_109,
                Constructor::construct(
                    (__tmp_109.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_114: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_115: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_112 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_112)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_114 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_115 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_37(
                                ParameterObject::bind(__tmp_114.as_pointer()),
                                ParameterObject::bind(__tmp_115.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_111, mut __tmp_113) => {
                        __tmp_111.with_mut(|__v: &mut Stream| __v.put((__tmp_113)));
                        (__tmp_111).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_110, mut __tmp_116) => {
                    __tmp_110.with_mut(|__v: &mut Stream| __v.put((__tmp_116)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_38(v: ParameterObject<CxxVector<(Value<Vec<i8>>, Value<i32>)>>) {
    let v = v.as_pointer();
    object!(x, ((Value<Vec<i8>>, Value<i32>)), |x| {
        Constructor::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_121: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_120: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_125: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_118 = {
                    ((match (
                        temporary!(__tmp_120, {
                            let __it = (temporary!(
                                __tmp_121 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_122 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <(Value<Vec<i8>>, Value<i32>)>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_120.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_119, __tmp_123) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_119).clone()).bind_lvalue_const(),
                                ((__tmp_123).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_118)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_125 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_126 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_39(
                        ParameterObject::bind(__tmp_125.as_pointer()),
                        ParameterObject::bind(__tmp_126.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_117, mut __tmp_124) => {
                __tmp_117.with_mut(|__v: &mut Stream| __v.put((__tmp_124)));
            }
        }
    };
    {
        temporary!(__tmp_131: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_137: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_138: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_136: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_128 = {
                    ((match (
                        temporary!(__tmp_130, {
                            let __it = (temporary!(
                                __tmp_131 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_132 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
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
                                (__tmp_130.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_129, __tmp_133) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_129).clone()).bind_lvalue_const(),
                                ((__tmp_133).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_128)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_136,
                        ({
                            temporary!(
                                __tmp_137 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_138 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_40(
                                __tmp_136.as_pointer(),
                                ParameterObject::bind(__tmp_137.as_pointer()),
                                ParameterObject::bind(__tmp_138.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_135, __tmp_139) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_135).clone()).bind_lvalue_const(),
                            ((__tmp_139).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_127, mut __tmp_134) => {
                __tmp_127.with_mut(|__v: &mut Stream| __v.put((__tmp_134)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_143 = {
                        (LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_143)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_142, mut __tmp_144) => {
                    __tmp_142.with_mut(|__v: &mut Stream| __v.put((__tmp_144)));
                    (__tmp_142).clone()
                }
            },
            {
                (!LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_141, mut __tmp_145) => {
                __tmp_141.with_mut(|__v: &mut Stream| __v.put((__tmp_145)));
                (__tmp_141).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_140, mut __tmp_146) => {
            __tmp_140.with_mut(|__v: &mut Stream| __v.put((__tmp_146)));
        }
    };
    {
        temporary!(__tmp_147: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_148: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_147 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_148 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<(Value<Vec<i8>>, Value<i32>)> {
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
        temporary!(__tmp_151: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_150: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_149: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_153: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_149, Constructor::construct((__tmp_149.as_pointer()), ((temporary!(__tmp_150, {let __it = (temporary!(__tmp_151 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_152 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_150.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <(Value<Vec<i8>>, Value<i32>)  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_150.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_153, Constructor::construct((__tmp_153.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_158: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_156 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_156)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_158 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_159 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_41(
                                ParameterObject::bind(__tmp_158.as_pointer()),
                                ParameterObject::bind(__tmp_159.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_155, mut __tmp_157) => {
                        __tmp_155.with_mut(|__v: &mut Stream| __v.put((__tmp_157)));
                        (__tmp_155).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_154, mut __tmp_160) => {
                    __tmp_154.with_mut(|__v: &mut Stream| __v.put((__tmp_160)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_42(v: ParameterObject<CxxVector<(Value<i32>, Value<Vec<i8>>)>>) {
    let v = v.as_pointer();
    object!(x, ((Value<i32>, Value<Vec<i8>>)), |x| {
        Constructor::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_165: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_166: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_164: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_170: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_162 = {
                    ((match (
                        temporary!(__tmp_164, {
                            let __it = (temporary!(
                                __tmp_165 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_166 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <(Value<i32>, Value<Vec<i8>>)>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_164.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_163, __tmp_167) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_163).clone()).bind_lvalue_const(),
                                ((__tmp_167).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_162)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_169 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_170 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_43(
                        ParameterObject::bind(__tmp_169.as_pointer()),
                        ParameterObject::bind(__tmp_170.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_161, mut __tmp_168) => {
                __tmp_161.with_mut(|__v: &mut Stream| __v.put((__tmp_168)));
            }
        }
    };
    {
        temporary!(__tmp_175: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_176: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_174: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_181: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_182: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_180: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_172 = {
                    ((match (
                        temporary!(__tmp_174, {
                            let __it = (temporary!(
                                __tmp_175 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_176 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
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
                                (__tmp_174.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_173, __tmp_177) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_173).clone()).bind_lvalue_const(),
                                ((__tmp_177).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_172)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_180,
                        ({
                            temporary!(
                                __tmp_181 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_182 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_44(
                                __tmp_180.as_pointer(),
                                ParameterObject::bind(__tmp_181.as_pointer()),
                                ParameterObject::bind(__tmp_182.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_179, __tmp_183) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_179).clone()).bind_lvalue_const(),
                            ((__tmp_183).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_171, mut __tmp_178) => {
                __tmp_171.with_mut(|__v: &mut Stream| __v.put((__tmp_178)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_187 = {
                        (LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_187)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_186, mut __tmp_188) => {
                    __tmp_186.with_mut(|__v: &mut Stream| __v.put((__tmp_188)));
                    (__tmp_186).clone()
                }
            },
            {
                (!LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_185, mut __tmp_189) => {
                __tmp_185.with_mut(|__v: &mut Stream| __v.put((__tmp_189)));
                (__tmp_185).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_184, mut __tmp_190) => {
            __tmp_184.with_mut(|__v: &mut Stream| __v.put((__tmp_190)));
        }
    };
    {
        temporary!(__tmp_191: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_192: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_191 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_192 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<(Value<i32>, Value<Vec<i8>>)> {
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
        temporary!(__tmp_195: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_196: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_194: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_193: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_197: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_193, Constructor::construct((__tmp_193.as_pointer()), ((temporary!(__tmp_194, {let __it = (temporary!(__tmp_195 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_196 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_194.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <(Value<i32>, Value<Vec<i8>>)  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_194.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_197, Constructor::construct((__tmp_197.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_202: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_203: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_200 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_200)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_202 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_203 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_45(
                                ParameterObject::bind(__tmp_202.as_pointer()),
                                ParameterObject::bind(__tmp_203.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_199, mut __tmp_201) => {
                        __tmp_199.with_mut(|__v: &mut Stream| __v.put((__tmp_201)));
                        (__tmp_199).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_198, mut __tmp_204) => {
                    __tmp_198.with_mut(|__v: &mut Stream| __v.put((__tmp_204)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_46(v: ParameterObject<CxxVector<Box<[Vec<i8>]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        (Box<[Vec<i8>]>),
        |x| match (({ (*v.upgrade().deref()).element((1_usize)) }),) {
            (__tmp_205,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<Vec<i8>> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_205.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_210: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_211: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_209: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_215: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_207 = {
                    ((match (
                        temporary!(__tmp_209, {
                            let __it = (temporary!(
                                __tmp_210 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_211 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <Box<[Vec<i8>]>>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_209.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_208, __tmp_212) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_208).clone()).bind_lvalue_const(),
                                ((__tmp_212).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_207)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_214 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_215 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_47(
                        ParameterObject::bind(__tmp_214.as_pointer()),
                        ParameterObject::bind(__tmp_215.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_206, mut __tmp_213) => {
                __tmp_206.with_mut(|__v: &mut Stream| __v.put((__tmp_213)));
            }
        }
    };
    {
        temporary!(__tmp_220: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_221: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_219: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_226: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_227: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_225: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_217 = {
                    ((match (
                        temporary!(__tmp_219, {
                            let __it = (temporary!(
                                __tmp_220 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_221 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<Box<[Vec<i8>]>>, |__this| {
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
                                (__tmp_219.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_218, __tmp_222) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_218).clone()).bind_lvalue_const(),
                                ((__tmp_222).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_217)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_225,
                        ({
                            temporary!(
                                __tmp_226 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_227 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_48(
                                __tmp_225.as_pointer(),
                                ParameterObject::bind(__tmp_226.as_pointer()),
                                ParameterObject::bind(__tmp_227.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_224, __tmp_228) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_224).clone()).bind_lvalue_const(),
                            ((__tmp_228).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_216, mut __tmp_223) => {
                __tmp_216.with_mut(|__v: &mut Stream| __v.put((__tmp_223)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_232 = {
                        (is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_232)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_231, mut __tmp_233) => {
                    __tmp_231.with_mut(|__v: &mut Stream| __v.put((__tmp_233)));
                    (__tmp_231).clone()
                }
            },
            {
                (is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_230, mut __tmp_234) => {
                __tmp_230.with_mut(|__v: &mut Stream| __v.put((__tmp_234)));
                (__tmp_230).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_229, mut __tmp_235) => {
            __tmp_229.with_mut(|__v: &mut Stream| __v.put((__tmp_235)));
        }
    };
    {
        temporary!(__tmp_236: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_237: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_236 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_237 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Box<[Vec<i8>]>> {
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
        temporary!(__tmp_240: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_241: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_239: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_238: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_242: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_238,
                Constructor::construct(
                    (__tmp_238.as_pointer()),
                    ((temporary!(__tmp_239, {
                        let __it = (temporary!(
                            __tmp_240 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_241 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_239.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<Box<[Vec<i8>]>>, |__this| {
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
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <Box<[Vec<i8>]> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_239.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_242,
                Constructor::construct(
                    (__tmp_242.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_247: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_248: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_245 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_245)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_247 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_248 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_49(
                                ParameterObject::bind(__tmp_247.as_pointer()),
                                ParameterObject::bind(__tmp_248.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_244, mut __tmp_246) => {
                        __tmp_244.with_mut(|__v: &mut Stream| __v.put((__tmp_246)));
                        (__tmp_244).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_243, mut __tmp_249) => {
                    __tmp_243.with_mut(|__v: &mut Stream| __v.put((__tmp_249)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_50(v: ParameterObject<CxxVector<Box<[i32]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        (Box<[i32]>),
        |x| match (({ (*v.upgrade().deref()).element((1_usize)) }),) {
            (__tmp_250,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<i32> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_250.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_255: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_256: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_254: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_259: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_260: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_252 = {
                    ((match (
                        temporary!(__tmp_254, {
                            let __it = (temporary!(
                                __tmp_255 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_256 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value =
                                <Box<[i32]>>::reference_from((x.as_pointer()).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_254.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_253, __tmp_257) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_253).clone()).bind_lvalue_const(),
                                ((__tmp_257).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_252)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_259 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_260 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_51(
                        ParameterObject::bind(__tmp_259.as_pointer()),
                        ParameterObject::bind(__tmp_260.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_251, mut __tmp_258) => {
                __tmp_251.with_mut(|__v: &mut Stream| __v.put((__tmp_258)));
            }
        }
    };
    {
        temporary!(__tmp_265: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_266: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_264: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_271: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_272: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_270: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_262 = {
                    ((match (
                        temporary!(__tmp_264, {
                            let __it = (temporary!(
                                __tmp_265 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_266 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<Box<[i32]>>, |__this| {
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
                                (__tmp_264.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_263, __tmp_267) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_263).clone()).bind_lvalue_const(),
                                ((__tmp_267).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_262)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_270,
                        ({
                            temporary!(
                                __tmp_271 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_272 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_52(
                                __tmp_270.as_pointer(),
                                ParameterObject::bind(__tmp_271.as_pointer()),
                                ParameterObject::bind(__tmp_272.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_269, __tmp_273) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_269).clone()).bind_lvalue_const(),
                            ((__tmp_273).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_261, mut __tmp_268) => {
                __tmp_261.with_mut(|__v: &mut Stream| __v.put((__tmp_268)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_277 = {
                        (is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_277)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_276, mut __tmp_278) => {
                    __tmp_276.with_mut(|__v: &mut Stream| __v.put((__tmp_278)));
                    (__tmp_276).clone()
                }
            },
            {
                (is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_275, mut __tmp_279) => {
                __tmp_275.with_mut(|__v: &mut Stream| __v.put((__tmp_279)));
                (__tmp_275).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_274, mut __tmp_280) => {
            __tmp_274.with_mut(|__v: &mut Stream| __v.put((__tmp_280)));
        }
    };
    {
        temporary!(__tmp_281: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_282: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_281 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_282 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<Box<[i32]>> {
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
        temporary!(__tmp_285: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_286: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_284: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_283: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_287: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_283,
                Constructor::construct(
                    (__tmp_283.as_pointer()),
                    ((temporary!(__tmp_284, {
                        let __it = (temporary!(
                            __tmp_285 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_286 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                (__tmp_284.as_pointer()),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(__write, RandomAccessIterator<Box<[i32]>>, |__this| {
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
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __write.as_pointer().bind_lvalue(),
                                    );
                                    <Box<[i32]> as AssignableFrom<_>>::assign_from(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        ),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                (__tmp_284.as_pointer()),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_287,
                Constructor::construct(
                    (__tmp_287.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        temporary!(__tmp_292: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_293: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_290 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_290)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_292 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_293 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_53(
                                ParameterObject::bind(__tmp_292.as_pointer()),
                                ParameterObject::bind(__tmp_293.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_289, mut __tmp_291) => {
                        __tmp_289.with_mut(|__v: &mut Stream| __v.put((__tmp_291)));
                        (__tmp_289).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_288, mut __tmp_294) => {
                    __tmp_288.with_mut(|__v: &mut Stream| __v.put((__tmp_294)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_54(
    v: ParameterObject<
        CxxVector<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) {
    let v = v.as_pointer();
    let x: Value<
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
    > = Rc::new(RefCell::new(
        (*({ (*v.upgrade().deref()).element((1_usize)) })
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_x = DestroyGuard::new(&x);
    {
        temporary!(__tmp_299: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_300: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_298: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_303: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_304: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_296 = {
                    ((match (
                        temporary!(__tmp_298, {
                            let __it = (temporary!(
                                __tmp_299 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_300 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >::reference_from((x .as_pointer() ).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_298.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_297, __tmp_301) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_297).clone()).bind_lvalue_const(),
                                ((__tmp_301).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_296)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_303 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_304 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_55(
                        ParameterObject::bind(__tmp_303.as_pointer()),
                        ParameterObject::bind(__tmp_304.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_295, mut __tmp_302) => {
                __tmp_295.with_mut(|__v: &mut Stream| __v.put((__tmp_302)));
            }
        }
    };
    {
        temporary!(__tmp_309: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_310: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_308: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_315: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_316: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_314: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_306 = {
                    ((match (
                        temporary!(__tmp_308, {
                            let __it = (temporary!(
                                __tmp_309 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_310 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) ));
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
                                (__tmp_308.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_307, __tmp_311) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_307).clone()).bind_lvalue_const(),
                                ((__tmp_311).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_306)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_314,
                        ({
                            temporary!(
                                __tmp_315 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_316 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_56(
                                __tmp_314.as_pointer(),
                                ParameterObject::bind(__tmp_315.as_pointer()),
                                ParameterObject::bind(__tmp_316.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_313, __tmp_317) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_313).clone()).bind_lvalue_const(),
                            ((__tmp_317).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_305, mut __tmp_312) => {
                __tmp_305.with_mut(|__v: &mut Stream| __v.put((__tmp_312)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_321 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_26(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_321)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_20(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_320, mut __tmp_322) => {
                    __tmp_320.with_mut(|__v: &mut Stream| __v.put((__tmp_322)));
                    (__tmp_320).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_26(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_319, mut __tmp_323) => {
                __tmp_319.with_mut(|__v: &mut Stream| __v.put((__tmp_323)));
                (__tmp_319).clone()
            }
        },
        {
            ({
                operator_eq_20(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_318, mut __tmp_324) => {
            __tmp_318.with_mut(|__v: &mut Stream| __v.put((__tmp_324)));
        }
    };
    {
        temporary!(__tmp_325: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_326: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_325 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_326 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            > {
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
        temporary!(__tmp_329: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_330: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_328: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_327: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_331: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_327, Constructor::construct((__tmp_327.as_pointer()), ((temporary!(__tmp_328, {let __it = (temporary!(__tmp_329 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_330 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_328.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_328.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_331, Constructor::construct((__tmp_331.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_336: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_337: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_334 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_334)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_336 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_337 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_57(
                                ParameterObject::bind(__tmp_336.as_pointer()),
                                ParameterObject::bind(__tmp_337.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_333, mut __tmp_335) => {
                        __tmp_333.with_mut(|__v: &mut Stream| __v.put((__tmp_335)));
                        (__tmp_333).clone()
                    }
                },
                {
                    ({
                        operator_eq_20(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_332, mut __tmp_338) => {
                    __tmp_332.with_mut(|__v: &mut Stream| __v.put((__tmp_338)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_58(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v = v.as_pointer();
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(LvalueRef::bind(({ ((*v.upgrade().deref()) ).element((1_usize )) }) )));
    {
        temporary!(__tmp_343: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_344: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_342: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_347: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_348: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_340 = {
                    ((match (
                        temporary!(__tmp_342, {
                            let __it = (temporary!(
                                __tmp_343 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_344 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >::reference_from((x .as_pointer() ).bind_lvalue_const());
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_342.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_341, __tmp_345) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_341).clone()).bind_lvalue_const(),
                                ((__tmp_345).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_340)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_347 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_348 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_59(
                        ParameterObject::bind(__tmp_347.as_pointer()),
                        ParameterObject::bind(__tmp_348.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_339, mut __tmp_346) => {
                __tmp_339.with_mut(|__v: &mut Stream| __v.put((__tmp_346)));
            }
        }
    };
    {
        temporary!(__tmp_353: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_354: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_352: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_359: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_360: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_358: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_350 = {
                    ((match (
                        temporary!(__tmp_352, {
                            let __it = (temporary!(
                                __tmp_353 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_354 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(__best, RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) ));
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
                                (__tmp_352.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_351, __tmp_355) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_351).clone()).bind_lvalue_const(),
                                ((__tmp_355).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_350)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_358,
                        ({
                            temporary!(
                                __tmp_359 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_360 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_60(
                                __tmp_358.as_pointer(),
                                ParameterObject::bind(__tmp_359.as_pointer()),
                                ParameterObject::bind(__tmp_360.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_357, __tmp_361) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_357).clone()).bind_lvalue_const(),
                            ((__tmp_361).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_349, mut __tmp_356) => {
                __tmp_349.with_mut(|__v: &mut Stream| __v.put((__tmp_356)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_365 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_9(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_365)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_8(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_364, mut __tmp_366) => {
                    __tmp_364.with_mut(|__v: &mut Stream| __v.put((__tmp_366)));
                    (__tmp_364).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_9(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_363, mut __tmp_367) => {
                __tmp_363.with_mut(|__v: &mut Stream| __v.put((__tmp_367)));
                (__tmp_363).clone()
            }
        },
        {
            ({
                operator_eq_8(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_362, mut __tmp_368) => {
            __tmp_362.with_mut(|__v: &mut Stream| __v.put((__tmp_368)));
        }
    };
    {
        temporary!(__tmp_369: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_370: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_369 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_370 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let __index: Value<isize> = Rc::new(RefCell::new(__i)); Subscripting::subscripting( __first.as_pointer().bind_lvalue_const(), __index.as_pointer().bind_lvalue_const(), ).as_pointer() };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    {
        temporary!(__tmp_373: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_374: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_372: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_371: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_375: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_371, Constructor::construct((__tmp_371.as_pointer()), ((temporary!(__tmp_372, {let __it = (temporary!(__tmp_373 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_374 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_372.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_372.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_375, Constructor::construct((__tmp_375.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_380: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_381: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_378 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_378)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_380 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_381 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_61(
                                ParameterObject::bind(__tmp_380.as_pointer()),
                                ParameterObject::bind(__tmp_381.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_377, mut __tmp_379) => {
                        __tmp_377.with_mut(|__v: &mut Stream| __v.put((__tmp_379)));
                        (__tmp_377).clone()
                    }
                },
                {
                    ({
                        operator_eq_8(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_376, mut __tmp_382) => {
                    __tmp_376.with_mut(|__v: &mut Stream| __v.put((__tmp_382)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_62(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = v.as_pointer();
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_6(LvalueRef::bind(
            ({ (*v.upgrade().deref()).element((1_usize)) })
        ))
    );
    {
        temporary!(__tmp_387: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_388: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_386: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_391: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_392: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_384 = {
                    ((match (
                        temporary!(__tmp_386, {
                            let __it = (temporary!(
                                __tmp_387 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_388 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value = <std_list_int__std_allocator_int__>::reference_from(
                                (x.as_pointer()).bind_lvalue_const(),
                            );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_386.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_385, __tmp_389) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_385).clone()).bind_lvalue_const(),
                                ((__tmp_389).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_384)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_391 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_392 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_63(
                        ParameterObject::bind(__tmp_391.as_pointer()),
                        ParameterObject::bind(__tmp_392.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_383, mut __tmp_390) => {
                __tmp_383.with_mut(|__v: &mut Stream| __v.put((__tmp_390)));
            }
        }
    };
    {
        temporary!(__tmp_397: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_398: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_396: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_403: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_404: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_402: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_394 = {
                    ((match (
                        temporary!(__tmp_396, {
                            let __it = (temporary!(
                                __tmp_397 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_398 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<std_list_int__std_allocator_int__>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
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
                                (__tmp_396.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_395, __tmp_399) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_395).clone()).bind_lvalue_const(),
                                ((__tmp_399).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_394)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_402,
                        ({
                            temporary!(
                                __tmp_403 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_404 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_64(
                                __tmp_402.as_pointer(),
                                ParameterObject::bind(__tmp_403.as_pointer()),
                                ParameterObject::bind(__tmp_404.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_401, __tmp_405) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_401).clone()).bind_lvalue_const(),
                            ((__tmp_405).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_393, mut __tmp_400) => {
                __tmp_393.with_mut(|__v: &mut Stream| __v.put((__tmp_400)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_409 = {
                        (libcc2rs::is_lt(
                            ({
                                operator_cmp_29(
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((0_usize)) }),
                                    ),
                                    LvalueRef::bind(
                                        ({ (*v.upgrade().deref()).element((1_usize)) }),
                                    ),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_409)));
                    libcc2rs::cout()
                },
                {
                    ({
                        operator_eq_28(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_408, mut __tmp_410) => {
                    __tmp_408.with_mut(|__v: &mut Stream| __v.put((__tmp_410)));
                    (__tmp_408).clone()
                }
            },
            {
                (libcc2rs::is_gteq(
                    ({
                        operator_cmp_29(
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((2_usize)) })),
                        )
                    }),
                ))
            },
        ) {
            (__tmp_407, mut __tmp_411) => {
                __tmp_407.with_mut(|__v: &mut Stream| __v.put((__tmp_411)));
                (__tmp_407).clone()
            }
        },
        {
            ({
                operator_eq_28(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind(({ (*v.upgrade().deref()).element((0_usize)) })),
                )
            })
        },
    ) {
        (__tmp_406, mut __tmp_412) => {
            __tmp_406.with_mut(|__v: &mut Stream| __v.put((__tmp_412)));
        }
    };
    {
        temporary!(__tmp_413: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_414: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_413 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_414 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<std_list_int__std_allocator_int__> {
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
        temporary!(__tmp_417: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_418: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_416: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_415: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_419: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_415, Constructor::construct((__tmp_415.as_pointer()), ((temporary!(__tmp_416, {let __it = (temporary!(__tmp_417 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_418 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_416.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_list_int__std_allocator_int__> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <std_list_int__std_allocator_int__  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_416.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_419, Constructor::construct((__tmp_419.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_424: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_425: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_422 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_422)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_424 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_425 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_65(
                                ParameterObject::bind(__tmp_424.as_pointer()),
                                ParameterObject::bind(__tmp_425.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_421, mut __tmp_423) => {
                        __tmp_421.with_mut(|__v: &mut Stream| __v.put((__tmp_423)));
                        (__tmp_421).clone()
                    }
                },
                {
                    ({
                        operator_eq_28(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element((0_usize)) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element((1_usize)) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind(({ (*v.upgrade().deref()).element((1_usize)) })),
                        )
                    })
                },
            ) {
                (__tmp_420, mut __tmp_426) => {
                    __tmp_420.with_mut(|__v: &mut Stream| __v.put((__tmp_426)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
}
pub fn run_66(v: ParameterObject<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>) {
    let v = v.as_pointer();
    object!(x, (CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>), |x| {
        CxxVector::construct(
            (x.clone()),
            (({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_431: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_432: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_430: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_435: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_436: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_428 = {
                    ((match (
                        temporary!(__tmp_430, {
                            let __it = (temporary!(
                                __tmp_431 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_432 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            let __value =
                                <CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>::reference_from(
                                    (x.as_pointer()).bind_lvalue_const(),
                                );
                            while NotEqualComparable::is_not_equal(
                                __it.as_pointer().bind_lvalue_const(),
                                __last.as_pointer().bind_lvalue_const(),
                            ) && !Cpp17EqualityComparable::is_equal(
                                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                __value.clone(),
                            ) {
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            Constructor::construct(
                                (__tmp_430.as_pointer()),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_429, __tmp_433) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_429).clone()).bind_lvalue_const(),
                                ((__tmp_433).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_428)));
                libcc2rs::cout()
            },
            {
                (({
                    temporary!(__tmp_435 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_436 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_67(
                        ParameterObject::bind(__tmp_435.as_pointer()),
                        ParameterObject::bind(__tmp_436.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64)
            },
        ) {
            (__tmp_427, mut __tmp_434) => {
                __tmp_427.with_mut(|__v: &mut Stream| __v.put((__tmp_434)));
            }
        }
    };
    {
        temporary!(__tmp_441: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_442: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_440: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_447: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_448: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_446: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_438 = {
                    ((match (
                        temporary!(__tmp_440, {
                            let __it = (temporary!(
                                __tmp_441 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_442 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            ))
                            .bind_parameter_object();
                            object!(
                                __best,
                                RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
                                |__this| Constructor::construct(
                                    __this,
                                    (__it.as_pointer().bind_lvalue_const(),)
                                )
                            );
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
                                (__tmp_440.as_pointer()),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_439, __tmp_443) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_439).clone()).bind_lvalue_const(),
                                ((__tmp_443).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_438)));
                libcc2rs::cout()
            },
            {
                ((match (
                    temporary!(
                        __tmp_446,
                        ({
                            temporary!(
                                __tmp_447 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_448 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            min_element_68(
                                __tmp_446.as_pointer(),
                                ParameterObject::bind(__tmp_447.as_pointer()),
                                ParameterObject::bind(__tmp_448.as_pointer()),
                            )
                        })
                    ),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_445, __tmp_449) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_445).clone()).bind_lvalue_const(),
                            ((__tmp_449).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64)
            },
        ) {
            (__tmp_437, mut __tmp_444) => {
                __tmp_437.with_mut(|__v: &mut Stream| __v.put((__tmp_444)));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_453 = {
                        (is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        )))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_453)));
                    libcc2rs::cout()
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_452, mut __tmp_454) => {
                    __tmp_452.with_mut(|__v: &mut Stream| __v.put((__tmp_454)));
                    (__tmp_452).clone()
                }
            },
            {
                (is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((2_usize)) }).bind_lvalue_const(),
                )))
            },
        ) {
            (__tmp_451, mut __tmp_455) => {
                __tmp_451.with_mut(|__v: &mut Stream| __v.put((__tmp_455)));
                (__tmp_451).clone()
            }
        },
        {
            (Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
            ))
        },
    ) {
        (__tmp_450, mut __tmp_456) => {
            __tmp_450.with_mut(|__v: &mut Stream| __v.put((__tmp_456)));
        }
    };
    {
        temporary!(__tmp_457: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_458: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_457 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_458 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
                    .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> {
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
        temporary!(__tmp_461: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_462: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_460: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_459: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_463: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_459, Constructor::construct((__tmp_459.as_pointer()), ((temporary!(__tmp_460, {let __it = (temporary!(__tmp_461 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_462 = Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct((__tmp_460.as_pointer()), (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); <CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>  as AssignableFrom<_>>::assign_from(Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const())); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct((__tmp_460.as_pointer()), (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_463, Constructor::construct((__tmp_463.as_pointer()), ((({ Rc::new(RefCell::new(((*v.upgrade().deref()) ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_468: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_469: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_466 = { (((*v.upgrade().deref()).size()) as u64) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_466)));
                        libcc2rs::cout()
                    },
                    {
                        ({
                            temporary!(
                                __tmp_468 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_469 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_69(
                                ParameterObject::bind(__tmp_468.as_pointer()),
                                ParameterObject::bind(__tmp_469.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        })
                    },
                ) {
                    (__tmp_465, mut __tmp_467) => {
                        __tmp_465.with_mut(|__v: &mut Stream| __v.put((__tmp_467)));
                        (__tmp_465).clone()
                    }
                },
                {
                    (Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element((0_usize)) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element((1_usize)) }).bind_lvalue_const(),
                    ))
                },
            ) {
                (__tmp_464, mut __tmp_470) => {
                    __tmp_464.with_mut(|__v: &mut Stream| __v.put((__tmp_470)));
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
    {
        temporary!(__tmp_472: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_471: Value<CxxVector<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_471,
                CxxVector::construct(
                    (__tmp_471.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_472, {
                            CxxVector::construct(
                                (__tmp_472.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_472.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_472.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    ((Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct((__tmp_472.as_pointer().decay().offset(3)), ());
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_30(ParameterObject::bind(__tmp_471.as_pointer()))
        })
    };
    {
        temporary!(__tmp_475: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_476: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_477: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_478: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_474: Value<Box<[ CxxVector<Vec<i8>> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_473: Value<CxxVector<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_473,
                CxxVector::construct(
                    (__tmp_473.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_474, {
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_475 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_476 = Rc::new(RefCell::new(Box::<[_]>::from([
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"a"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                            {
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"c"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            },
                                        ])))
                                    )
                                    .decay()),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_477 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_474.as_pointer().decay().offset(3)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_478 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_34(ParameterObject::bind(__tmp_473.as_pointer()))
        })
    };
    {
        temporary!(__tmp_480: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_479: Value<CxxVector<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_479,
                CxxVector::construct(
                    (__tmp_479.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_480 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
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
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((9)))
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
                                    Rc::new(RefCell::new((1)))
                                ),
                                (
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    )),
                                    Rc::new(RefCell::new((2)))
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_38(ParameterObject::bind(__tmp_479.as_pointer()))
        })
    };
    {
        temporary!(__tmp_482: Value<Box<[ (Value<i32>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_481: Value<CxxVector<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_481,
                CxxVector::construct(
                    (__tmp_481.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_482 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new((2))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((1))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((2))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                                (
                                    Rc::new(RefCell::new((1))),
                                    Rc::new(RefCell::new(
                                        ({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        })
                                    ))
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_42(ParameterObject::bind(__tmp_481.as_pointer()))
        })
    };
    {
        temporary!(__tmp_484: Value<Box<[ Box<[Vec<i8>]> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_483: Value<CxxVector<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_483,
                CxxVector::construct(
                    (__tmp_483.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_484 = Rc::new(RefCell::new(Box::<[_]>::from([
                                Box::<[Vec<i8>]>::from(
                                    ([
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
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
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
                                    ])
                                ),
                                Box::<[Vec<i8>]>::from(
                                    ([
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                        {
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },
                                    ])
                                ),
                            ])))
                        )
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_46(ParameterObject::bind(__tmp_483.as_pointer()))
        })
    };
    {
        temporary!(__tmp_485: Value<CxxVector<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_485,
                CxxVector::construct(
                    (__tmp_485.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([
                            Box::<[i32]>::from(([2, 1,])),
                            Box::<[i32]>::from(([1, 2,])),
                            Box::<[i32]>::from(([2, 1,])),
                            Box::<[i32]>::from(([0, 5,])),
                        ]))))
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_50(ParameterObject::bind(__tmp_485.as_pointer()))
        })
    };
    {
        temporary!(__tmp_488: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_489: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_490: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_491: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_487: Value<Box<[ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_486: Value<CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_486, CxxVector::construct((__tmp_486.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_487, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_487.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_488 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_487.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_489 = Rc::new(RefCell::new(9 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_487.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_490 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_487.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_491 = Rc::new(RefCell::new(2 ))) )) ;
} ).decay() ), 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_54(ParameterObject::bind(__tmp_486.as_pointer()))
        })
    };
    {
        temporary!(__tmp_495: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_494: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_497: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_496: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_499: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_498: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_501: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_500: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_493: Value<Box<[ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_492: Value<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_492, CxxVector::construct((__tmp_492.as_pointer()), (((Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_493, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(__tmp_493.as_pointer().decay().offset(0), ParameterObject::bind(temporary!(__tmp_494 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_495 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(__tmp_493.as_pointer().decay().offset(1), ParameterObject::bind(temporary!(__tmp_496 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_497 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 2) )))) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(__tmp_493.as_pointer().decay().offset(2), ParameterObject::bind(temporary!(__tmp_498 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_499 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) ) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_5(__tmp_493.as_pointer().decay().offset(3), ParameterObject::bind(temporary!(__tmp_500 = Rc::new(RefCell::new(CxxInitializerList::new((temporary!(__tmp_501 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay() ), 1) )))) ) ;
} ).decay() ), 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_58(ParameterObject::bind(__tmp_492.as_pointer()))
        })
    };
    {
        temporary!(__tmp_505: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_504: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_507: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_506: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_509: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_508: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_503: Value<Box<[ std_list_int__std_allocator_int__ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_502: Value<CxxVector<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_502,
                CxxVector::construct(
                    (__tmp_502.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_503, {
                            std_list_int__std_allocator_int__::constructor_5(
                                __tmp_503.as_pointer().decay().offset(0),
                                ParameterObject::bind(temporary!(
                                    __tmp_504 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_505 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_5(
                                __tmp_503.as_pointer().decay().offset(1),
                                ParameterObject::bind(temporary!(
                                    __tmp_506 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_507 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([2,])))
                                        )
                                        .decay()),
                                        1
                                    )))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_5(
                                __tmp_503.as_pointer().decay().offset(2),
                                ParameterObject::bind(temporary!(
                                    __tmp_508 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        (temporary!(
                                            __tmp_509 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay()),
                                        2
                                    )))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                __tmp_503.as_pointer().decay().offset(3),
                            );
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_62(ParameterObject::bind(__tmp_502.as_pointer()))
        })
    };
    {
        temporary!(__tmp_512: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_513: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_514: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_511: Value<Box<[ CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_510: Value<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_510,
                CxxVector::construct(
                    (__tmp_510.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(__tmp_511, {
                            CxxVector::construct(
                                (__tmp_511.as_pointer().decay().offset(0)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_512 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"b"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_511.as_pointer().decay().offset(1)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_513 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"a"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                (__tmp_511.as_pointer().decay().offset(2)),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (temporary!(
                                        __tmp_514 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"b"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            )),
                                            Rc::new(RefCell::new(
                                                ({
                                                    let mut __bytes =
                                                        (Ptr::<i8>::from_string_literal(b"c"))
                                                            .to_c_bytes();
                                                    __bytes.push(0);
                                                    __bytes
                                                })
                                            ))
                                        ),])))
                                    )
                                    .decay()),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct((__tmp_511.as_pointer().decay().offset(3)), ());
                        })
                        .decay()),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_66(ParameterObject::bind(__tmp_510.as_pointer()))
        })
    };
    0
}
pub fn advance_by_70(
    it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_71(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_72(
    it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_73(
    it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_74(
    it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_75(
    it: LvalueRef<RandomAccessIterator<Box<[i32]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_76(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_77(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_78(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_79(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new((n as isize)));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_80(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_70(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_81(it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_71(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_82(it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_72(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_83(it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_73(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_84(it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_74(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_85(it: LvalueRef<RandomAccessIterator<Box<[i32]>>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_75(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_86(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_76(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_87(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_77(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_88(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_78(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_89(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    ({ advance_by_79(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn distance_between_90(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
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
pub fn distance_between_91(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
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
pub fn distance_between_92(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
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
pub fn distance_between_93(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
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
pub fn distance_between_94(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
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
pub fn distance_between_95(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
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
pub fn distance_between_96(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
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
pub fn distance_between_97(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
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
pub fn distance_between_98(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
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
pub fn distance_between_99(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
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
pub fn distance_100(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_515: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_516: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_515,
                Constructor::construct(
                    (__tmp_515.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_516,
                Constructor::construct(
                    (__tmp_516.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_90(
                ParameterObject::bind(__tmp_515.as_pointer()),
                ParameterObject::bind(__tmp_516.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_101(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_517: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_518: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_517,
                Constructor::construct(
                    (__tmp_517.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_518,
                Constructor::construct(
                    (__tmp_518.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_91(
                ParameterObject::bind(__tmp_517.as_pointer()),
                ParameterObject::bind(__tmp_518.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_102(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_519: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_520: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_519,
                Constructor::construct(
                    (__tmp_519.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_520,
                Constructor::construct(
                    (__tmp_520.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_92(
                ParameterObject::bind(__tmp_519.as_pointer()),
                ParameterObject::bind(__tmp_520.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_103(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_521: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_522: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_521,
                Constructor::construct(
                    (__tmp_521.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_522,
                Constructor::construct(
                    (__tmp_522.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_93(
                ParameterObject::bind(__tmp_521.as_pointer()),
                ParameterObject::bind(__tmp_522.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_104(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_523: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_524: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_523,
                Constructor::construct(
                    (__tmp_523.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_524,
                Constructor::construct(
                    (__tmp_524.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_94(
                ParameterObject::bind(__tmp_523.as_pointer()),
                ParameterObject::bind(__tmp_524.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_105(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_525: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_526: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_525,
                Constructor::construct(
                    (__tmp_525.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_526,
                Constructor::construct(
                    (__tmp_526.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_95(
                ParameterObject::bind(__tmp_525.as_pointer()),
                ParameterObject::bind(__tmp_526.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_106(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_527: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_528: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_527,
                Constructor::construct(
                    (__tmp_527.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_528,
                Constructor::construct(
                    (__tmp_528.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_96(
                ParameterObject::bind(__tmp_527.as_pointer()),
                ParameterObject::bind(__tmp_528.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_107(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_529: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_530: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_529,
                Constructor::construct(
                    (__tmp_529.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_530,
                Constructor::construct(
                    (__tmp_530.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_97(
                ParameterObject::bind(__tmp_529.as_pointer()),
                ParameterObject::bind(__tmp_530.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_108(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_531: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_532: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_531,
                Constructor::construct(
                    (__tmp_531.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_532,
                Constructor::construct(
                    (__tmp_532.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_98(
                ParameterObject::bind(__tmp_531.as_pointer()),
                ParameterObject::bind(__tmp_532.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_109(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_533: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_534: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_533,
                Constructor::construct(
                    (__tmp_533.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_534,
                Constructor::construct(
                    (__tmp_534.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_99(
                ParameterObject::bind(__tmp_533.as_pointer()),
                ParameterObject::bind(__tmp_534.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn count_31(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_35(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_39(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_43(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_47(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_51(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_55(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_20(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_59(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_8(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_63(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                operator_eq_28(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_67(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if Cpp17EqualityComparable::is_equal(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((value).clone()).bind_lvalue_const(),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn lower_bound_110(
    __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_535: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_536: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_535,
                Constructor::construct(
                    (__tmp_535.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_536,
                Constructor::construct(
                    (__tmp_536.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_100(
                ParameterObject::bind(__tmp_535.as_pointer()),
                ParameterObject::bind(__tmp_536.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<CxxVector<i32>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_80(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_111(
    __return: Ptr<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_537: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_538: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_537,
                Constructor::construct(
                    (__tmp_537.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_538,
                Constructor::construct(
                    (__tmp_538.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_101(
                ParameterObject::bind(__tmp_537.as_pointer()),
                ParameterObject::bind(__tmp_538.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<CxxVector<Vec<i8>>>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_81(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_112(
    __return: Ptr<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_539: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_540: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_539,
                Constructor::construct(
                    (__tmp_539.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_540,
                Constructor::construct(
                    (__tmp_540.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_102(
                ParameterObject::bind(__tmp_539.as_pointer()),
                ParameterObject::bind(__tmp_540.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_82(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if LessThanComparable::is_less(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_113(
    __return: Ptr<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_541: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_542: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_541,
                Constructor::construct(
                    (__tmp_541.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_542,
                Constructor::construct(
                    (__tmp_542.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_103(
                ParameterObject::bind(__tmp_541.as_pointer()),
                ParameterObject::bind(__tmp_542.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_83(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if LessThanComparable::is_less(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_114(
    __return: Ptr<RandomAccessIterator<Box<[Vec<i8>]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_543: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_544: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_543,
                Constructor::construct(
                    (__tmp_543.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_544,
                Constructor::construct(
                    (__tmp_544.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_104(
                ParameterObject::bind(__tmp_543.as_pointer()),
                ParameterObject::bind(__tmp_544.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<Box<[Vec<i8>]>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_84(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(array_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_115(
    __return: Ptr<RandomAccessIterator<Box<[i32]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_545: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_546: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_545,
                Constructor::construct(
                    (__tmp_545.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_546,
                Constructor::construct(
                    (__tmp_546.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_105(
                ParameterObject::bind(__tmp_545.as_pointer()),
                ParameterObject::bind(__tmp_546.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<Box<[i32]>>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_85(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(array_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_116(
    __return: Ptr<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_547: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_548: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_547,
                Constructor::construct(
                    (__tmp_547.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_548,
                Constructor::construct(
                    (__tmp_548.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_106(
                ParameterObject::bind(__tmp_547.as_pointer()),
                ParameterObject::bind(__tmp_548.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> ), |middle| Constructor::construct((middle.clone()), (((first ).clone()).bind_lvalue_const(),)) );
        ({ advance_86(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_26(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_117(
    __return: Ptr< RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_549: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_550: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_549,
                Constructor::construct(
                    (__tmp_549.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_550,
                Constructor::construct(
                    (__tmp_550.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_107(
                ParameterObject::bind(__tmp_549.as_pointer()),
                ParameterObject::bind(__tmp_550.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |middle| Constructor::construct((middle.clone()), (((first ).clone()).bind_lvalue_const(),)) );
        ({ advance_87(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_9(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_118(
    __return: Ptr<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_551: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_552: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_551,
                Constructor::construct(
                    (__tmp_551.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_552,
                Constructor::construct(
                    (__tmp_552.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_108(
                ParameterObject::bind(__tmp_551.as_pointer()),
                ParameterObject::bind(__tmp_552.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<std_list_int__std_allocator_int__>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_88(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if libcc2rs::is_lt(
            ({
                operator_cmp_29(
                    LvalueRef::bind(
                        (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            }),
        ) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_119(
    __return: Ptr<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_553: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_554: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_553,
                Constructor::construct(
                    (__tmp_553.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_554,
                Constructor::construct(
                    (__tmp_554.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_109(
                ParameterObject::bind(__tmp_553.as_pointer()),
                ParameterObject::bind(__tmp_554.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(
            middle,
            (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
            |middle| Constructor::construct(
                (middle.clone()),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        ({ advance_89(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if is_lt(CxxVector::compare_three_way(
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const())).as_pointer())
                .bind_lvalue_const(),
            ((value).clone()).bind_lvalue_const(),
        )) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        } else {
            n = half;
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn binary_search_33(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<CxxVector<i32>>), |it| {
        temporary!(__tmp_555: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_556: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_555,
                Constructor::construct(
                    (__tmp_555.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_556,
                Constructor::construct(
                    (__tmp_556.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_110(
                it.clone(),
                ParameterObject::bind(__tmp_555.as_pointer()),
                ParameterObject::bind(__tmp_556.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_37(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<CxxVector<Vec<i8>>>), |it| {
        temporary!(__tmp_557: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_558: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_557,
                Constructor::construct(
                    (__tmp_557.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_558,
                Constructor::construct(
                    (__tmp_558.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_111(
                it.clone(),
                ParameterObject::bind(__tmp_557.as_pointer()),
                ParameterObject::bind(__tmp_558.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_41(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
        |it| {
            temporary!(__tmp_559: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_560: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_559,
                    Constructor::construct(
                        (__tmp_559.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_560,
                    Constructor::construct(
                        (__tmp_560.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_112(
                    it.clone(),
                    ParameterObject::bind(__tmp_559.as_pointer()),
                    ParameterObject::bind(__tmp_560.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    )));
}
pub fn binary_search_45(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
        |it| {
            temporary!(__tmp_561: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_562: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_561,
                    Constructor::construct(
                        (__tmp_561.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_562,
                    Constructor::construct(
                        (__tmp_562.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_113(
                    it.clone(),
                    ParameterObject::bind(__tmp_561.as_pointer()),
                    ParameterObject::bind(__tmp_562.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(LessThanComparable::is_less(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    )));
}
pub fn binary_search_49(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<Box<[Vec<i8>]>>), |it| {
        temporary!(__tmp_563: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_564: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_563,
                Constructor::construct(
                    (__tmp_563.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_564,
                Constructor::construct(
                    (__tmp_564.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_114(
                it.clone(),
                ParameterObject::bind(__tmp_563.as_pointer()),
                ParameterObject::bind(__tmp_564.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_53(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<Box<[i32]>>), |it| {
        temporary!(__tmp_565: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_566: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_565,
                Constructor::construct(
                    (__tmp_565.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_566,
                Constructor::construct(
                    (__tmp_566.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_115(
                it.clone(),
                ParameterObject::bind(__tmp_565.as_pointer()),
                ParameterObject::bind(__tmp_566.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(array_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn binary_search_57(
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    value: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |it| {
            temporary!(__tmp_567: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_568: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_567,
                    Constructor::construct(
                        (__tmp_567.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_568,
                    Constructor::construct(
                        (__tmp_568.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_116(
                    it.clone(),
                    ParameterObject::bind(__tmp_567.as_pointer()),
                    ParameterObject::bind(__tmp_568.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_26(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_61(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |it| { temporary!(__tmp_569: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_570: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_569, Constructor::construct((__tmp_569.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_570, Constructor::construct((__tmp_570.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); lower_bound_117 ( it.clone() , ParameterObject::bind(__tmp_569.as_pointer()) , ParameterObject::bind(__tmp_570.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) } )  });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_9(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_65(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |it| {
            temporary!(__tmp_571: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_572: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_571,
                    Constructor::construct(
                        (__tmp_571.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_572,
                    Constructor::construct(
                        (__tmp_572.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_118(
                    it.clone(),
                    ParameterObject::bind(__tmp_571.as_pointer()),
                    ParameterObject::bind(__tmp_572.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt(
        ({
            operator_cmp_29(
                LvalueRef::bind((value).clone()),
                LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ),
            )
        }),
    )));
}
pub fn binary_search_69(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
        |it| {
            temporary!(__tmp_573: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_574: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_573,
                    Constructor::construct(
                        (__tmp_573.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_574,
                    Constructor::construct(
                        (__tmp_574.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_119(
                    it.clone(),
                    ParameterObject::bind(__tmp_573.as_pointer()),
                    ParameterObject::bind(__tmp_574.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            })
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(is_lt(CxxVector::compare_three_way(
        ((value).clone()).bind_lvalue_const(),
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer())
            .bind_lvalue_const(),
    ))));
}
pub fn min_element_32(
    __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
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
    object!(result, (RandomAccessIterator<CxxVector<i32>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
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
pub fn min_element_36(
    __return: Ptr<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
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
    object!(
        result,
        (RandomAccessIterator<CxxVector<Vec<i8>>>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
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
pub fn min_element_40(
    __return: Ptr<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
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
    object!(
        result,
        (RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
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
pub fn min_element_44(
    __return: Ptr<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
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
    object!(
        result,
        (RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if LessThanComparable::is_less(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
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
pub fn min_element_48(
    __return: Ptr<RandomAccessIterator<Box<[Vec<i8>]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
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
    object!(result, (RandomAccessIterator<Box<[Vec<i8>]>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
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
pub fn min_element_52(
    __return: Ptr<RandomAccessIterator<Box<[i32]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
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
    object!(result, (RandomAccessIterator<Box<[i32]>>), |result| {
        Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(array_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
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
pub fn min_element_56(
    __return: Ptr<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    first: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    last: ParameterObject<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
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
    object!(
        result,
        (
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >
        ),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_26(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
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
pub fn min_element_60(
    __return: Ptr< RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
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
    object!(result, (RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> ), |result| Constructor::construct((result.clone()), (((first ).clone()).bind_lvalue_const(),)) );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_9(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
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
pub fn min_element_64(
    __return: Ptr<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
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
    object!(
        result,
        (RandomAccessIterator<std_list_int__std_allocator_int__>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt(
                ({
                    operator_cmp_29(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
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
pub fn min_element_68(
    __return: Ptr<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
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
    object!(
        result,
        (RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>),
        |result| Constructor::construct((result.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if is_lt(CxxVector::compare_three_way(
                ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue_const(),
                ((Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                    .as_pointer())
                .bind_lvalue_const(),
            )) {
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
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_20(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_20(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a = a.as_pointer(); let b = b.const_cast(); __return .write ( ( { operator_eq_8 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write ( libcc2rs::is_lt((( { operator_cmp_9 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) )) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( libcc2rs::is_lt((( { operator_cmp_9 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) )) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write ( ( { operator_eq_8 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) } ) ) ;
} }
impl AssignableFrom<LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn assign_from ( lhs: LvalueRef<Self >, rhs: LvalueRef<Self >, ) -> LvalueRef<Self > { let lhs = lhs.as_pointer(); let rhs = rhs.as_pointer(); LvalueRef ::bind ( (assign!(lhs  = rhs ) ).as_pointer() ) } }
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_28(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_29(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt(
            ({ operator_cmp_29(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        ));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(
            ({ operator_eq_28(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl AssignableFrom<LvalueRef<Self>> for std_list_int__std_allocator_int__ {
    fn assign_from(lhs: LvalueRef<Self>, rhs: LvalueRef<Self>) -> LvalueRef<Self> {
        let lhs = lhs.as_pointer();
        let rhs = rhs.as_pointer();
        LvalueRef::bind((assign!(lhs = rhs)).as_pointer())
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__return.clone(), LvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_list_int__std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_list_int__std_allocator_int__::constructor_6(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_5(__return.clone(), RvalueRef::bind((args ).clone() )) ;
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(__return.clone(), RvalueRef::bind((args ).clone() )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_list_int__std_allocator_int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_list_int__std_allocator_int__::constructor_7(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = value_10.with(|_| ());
}
