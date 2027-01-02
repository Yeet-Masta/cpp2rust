extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn test_0(c: ParameterObject<CxxVector<i32>>) {
    let c = c.as_pointer();
    object!(i, RandomAccessIterator<i32>, |i| {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
            Addition::addition(
                i.clone(),
                (temporary!(__tmp_0 = Rc::new(RefCell::new((*c.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    object!(j, RandomAccessIterator<i32>, |j| {
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
            Addition::addition(
                j.clone(),
                (temporary!(__tmp_1 = Rc::new(RefCell::new((*c.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    {
        match (
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            {
                                                let mut __tmp_11 = {
                                                    Cpp17EqualityComparable::is_equal(
                                                        (i.as_pointer()).bind_lvalue_const(),
                                                        (j.as_pointer()).bind_lvalue_const(),
                                                    )
                                                };
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_11));
                                                libcc2rs::cout()
                                            },
                                            {
                                                Cpp17EqualityComparable::is_equal(
                                                    (j.as_pointer()).bind_lvalue_const(),
                                                    (i.as_pointer()).bind_lvalue_const(),
                                                )
                                            },
                                        ) {
                                            (__tmp_10, mut __tmp_12) => {
                                                __tmp_10
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_12));
                                                (__tmp_10).clone()
                                            }
                                        },
                                        {
                                            {
                                                __normal_iterator_operator_ExclaimEqual_1(
                                                    LvalueRef::bind(i.as_pointer()),
                                                    LvalueRef::bind(j.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_9, mut __tmp_13) => {
                                            __tmp_9.with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                                            (__tmp_9).clone()
                                        }
                                    },
                                    {
                                        {
                                            __normal_iterator_operator_Less_2(
                                                LvalueRef::bind(i.as_pointer()),
                                                LvalueRef::bind(j.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_8, mut __tmp_14) => {
                                        __tmp_8.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                                        (__tmp_8).clone()
                                    }
                                },
                                {
                                    {
                                        __normal_iterator_operator_Less_3(
                                            LvalueRef::bind(j.as_pointer()),
                                            LvalueRef::bind(i.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_7, mut __tmp_15) => {
                                    __tmp_7.with_mut(|__v: &mut Stream| __v.put(__tmp_15));
                                    (__tmp_7).clone()
                                }
                            },
                            {
                                {
                                    __normal_iterator_operator_Greater_4(
                                        LvalueRef::bind(i.as_pointer()),
                                        LvalueRef::bind(j.as_pointer()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_6, mut __tmp_16) => {
                                __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_16));
                                (__tmp_6).clone()
                            }
                        },
                        {
                            {
                                __normal_iterator_operator_LessEqual_5(
                                    LvalueRef::bind(i.as_pointer()),
                                    LvalueRef::bind(j.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_5, mut __tmp_17) => {
                            __tmp_5.with_mut(|__v: &mut Stream| __v.put(__tmp_17));
                            (__tmp_5).clone()
                        }
                    },
                    {
                        {
                            __normal_iterator_operator_GreaterEqual_6(
                                LvalueRef::bind(j.as_pointer()),
                                LvalueRef::bind(i.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_4, mut __tmp_18) => {
                        __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                        (__tmp_4).clone()
                    }
                },
                {
                    ({
                        __normal_iterator_operator_Minus_7(
                            LvalueRef::bind(j.as_pointer()),
                            LvalueRef::bind(i.as_pointer()),
                        )
                    }) as i64
                },
            ) {
                (__tmp_3, mut __tmp_19) => {
                    __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_19));
                    (__tmp_3).clone()
                }
            },
            {
                ({
                    __normal_iterator_operator_Minus_8(
                        LvalueRef::bind(i.as_pointer()),
                        LvalueRef::bind(j.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_2, mut __tmp_20) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_20));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
}
pub fn test_9(c: ParameterObject<Vec<i8>>) {
    let c = c.as_pointer();
    object!(i, RandomAccessIterator<i8>, |i| {
        temporary!(__tmp_21: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
            Addition::addition(
                i.clone(),
                (temporary!(
                    __tmp_21 = Rc::new(RefCell::new(RandomAccessIterator::Vec(c.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    object!(j, RandomAccessIterator<i8>, |j| {
        temporary!(__tmp_22: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
            Addition::addition(
                j.clone(),
                (temporary!(
                    __tmp_22 = Rc::new(RefCell::new(RandomAccessIterator::Vec(c.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    {
        match (
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            {
                                                let mut __tmp_32 = {
                                                    Cpp17EqualityComparable::is_equal(
                                                        (i.as_pointer()).bind_lvalue_const(),
                                                        (j.as_pointer()).bind_lvalue_const(),
                                                    )
                                                };
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_32));
                                                libcc2rs::cout()
                                            },
                                            {
                                                Cpp17EqualityComparable::is_equal(
                                                    (j.as_pointer()).bind_lvalue_const(),
                                                    (i.as_pointer()).bind_lvalue_const(),
                                                )
                                            },
                                        ) {
                                            (__tmp_31, mut __tmp_33) => {
                                                __tmp_31
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_33));
                                                (__tmp_31).clone()
                                            }
                                        },
                                        {
                                            {
                                                __normal_iterator_operator_ExclaimEqual_10(
                                                    LvalueRef::bind(i.as_pointer()),
                                                    LvalueRef::bind(j.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_30, mut __tmp_34) => {
                                            __tmp_30.with_mut(|__v: &mut Stream| __v.put(__tmp_34));
                                            (__tmp_30).clone()
                                        }
                                    },
                                    {
                                        {
                                            __normal_iterator_operator_Less_11(
                                                LvalueRef::bind(i.as_pointer()),
                                                LvalueRef::bind(j.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_29, mut __tmp_35) => {
                                        __tmp_29.with_mut(|__v: &mut Stream| __v.put(__tmp_35));
                                        (__tmp_29).clone()
                                    }
                                },
                                {
                                    {
                                        __normal_iterator_operator_Less_12(
                                            LvalueRef::bind(j.as_pointer()),
                                            LvalueRef::bind(i.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_28, mut __tmp_36) => {
                                    __tmp_28.with_mut(|__v: &mut Stream| __v.put(__tmp_36));
                                    (__tmp_28).clone()
                                }
                            },
                            {
                                {
                                    __normal_iterator_operator_Greater_13(
                                        LvalueRef::bind(i.as_pointer()),
                                        LvalueRef::bind(j.as_pointer()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_27, mut __tmp_37) => {
                                __tmp_27.with_mut(|__v: &mut Stream| __v.put(__tmp_37));
                                (__tmp_27).clone()
                            }
                        },
                        {
                            {
                                __normal_iterator_operator_LessEqual_14(
                                    LvalueRef::bind(i.as_pointer()),
                                    LvalueRef::bind(j.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_26, mut __tmp_38) => {
                            __tmp_26.with_mut(|__v: &mut Stream| __v.put(__tmp_38));
                            (__tmp_26).clone()
                        }
                    },
                    {
                        {
                            __normal_iterator_operator_GreaterEqual_15(
                                LvalueRef::bind(j.as_pointer()),
                                LvalueRef::bind(i.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_25, mut __tmp_39) => {
                        __tmp_25.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
                        (__tmp_25).clone()
                    }
                },
                {
                    ({
                        __normal_iterator_operator_Minus_16(
                            LvalueRef::bind(j.as_pointer()),
                            LvalueRef::bind(i.as_pointer()),
                        )
                    }) as i64
                },
            ) {
                (__tmp_24, mut __tmp_40) => {
                    __tmp_24.with_mut(|__v: &mut Stream| __v.put(__tmp_40));
                    (__tmp_24).clone()
                }
            },
            {
                ({
                    __normal_iterator_operator_Minus_17(
                        LvalueRef::bind(i.as_pointer()),
                        LvalueRef::bind(j.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_23, mut __tmp_41) => {
                __tmp_23.with_mut(|__v: &mut Stream| __v.put(__tmp_41));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
}
pub fn test_18(c: ParameterObject<CxxVector<Vec<i8>>>) {
    let c = c.as_pointer();
    object!(i, RandomAccessIterator<Vec<i8>>, |i| {
        temporary!(__tmp_42: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
            Addition::addition(
                i.clone(),
                (temporary!(__tmp_42 = Rc::new(RefCell::new((*c.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    object!(j, RandomAccessIterator<Vec<i8>>, |j| {
        temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
            Addition::addition(
                j.clone(),
                (temporary!(__tmp_43 = Rc::new(RefCell::new((*c.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    });
    {
        match (
            match (
                match (
                    match (
                        match (
                            match (
                                match (
                                    match (
                                        match (
                                            {
                                                let mut __tmp_53 = {
                                                    Cpp17EqualityComparable::is_equal(
                                                        (i.as_pointer()).bind_lvalue_const(),
                                                        (j.as_pointer()).bind_lvalue_const(),
                                                    )
                                                };
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_53));
                                                libcc2rs::cout()
                                            },
                                            {
                                                Cpp17EqualityComparable::is_equal(
                                                    (j.as_pointer()).bind_lvalue_const(),
                                                    (i.as_pointer()).bind_lvalue_const(),
                                                )
                                            },
                                        ) {
                                            (__tmp_52, mut __tmp_54) => {
                                                __tmp_52
                                                    .with_mut(|__v: &mut Stream| __v.put(__tmp_54));
                                                (__tmp_52).clone()
                                            }
                                        },
                                        {
                                            {
                                                __normal_iterator_operator_ExclaimEqual_19(
                                                    LvalueRef::bind(i.as_pointer()),
                                                    LvalueRef::bind(j.as_pointer()),
                                                )
                                            }
                                        },
                                    ) {
                                        (__tmp_51, mut __tmp_55) => {
                                            __tmp_51.with_mut(|__v: &mut Stream| __v.put(__tmp_55));
                                            (__tmp_51).clone()
                                        }
                                    },
                                    {
                                        {
                                            __normal_iterator_operator_Less_20(
                                                LvalueRef::bind(i.as_pointer()),
                                                LvalueRef::bind(j.as_pointer()),
                                            )
                                        }
                                    },
                                ) {
                                    (__tmp_50, mut __tmp_56) => {
                                        __tmp_50.with_mut(|__v: &mut Stream| __v.put(__tmp_56));
                                        (__tmp_50).clone()
                                    }
                                },
                                {
                                    {
                                        __normal_iterator_operator_Less_21(
                                            LvalueRef::bind(j.as_pointer()),
                                            LvalueRef::bind(i.as_pointer()),
                                        )
                                    }
                                },
                            ) {
                                (__tmp_49, mut __tmp_57) => {
                                    __tmp_49.with_mut(|__v: &mut Stream| __v.put(__tmp_57));
                                    (__tmp_49).clone()
                                }
                            },
                            {
                                {
                                    __normal_iterator_operator_Greater_22(
                                        LvalueRef::bind(i.as_pointer()),
                                        LvalueRef::bind(j.as_pointer()),
                                    )
                                }
                            },
                        ) {
                            (__tmp_48, mut __tmp_58) => {
                                __tmp_48.with_mut(|__v: &mut Stream| __v.put(__tmp_58));
                                (__tmp_48).clone()
                            }
                        },
                        {
                            {
                                __normal_iterator_operator_LessEqual_23(
                                    LvalueRef::bind(i.as_pointer()),
                                    LvalueRef::bind(j.as_pointer()),
                                )
                            }
                        },
                    ) {
                        (__tmp_47, mut __tmp_59) => {
                            __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_59));
                            (__tmp_47).clone()
                        }
                    },
                    {
                        {
                            __normal_iterator_operator_GreaterEqual_24(
                                LvalueRef::bind(j.as_pointer()),
                                LvalueRef::bind(i.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_46, mut __tmp_60) => {
                        __tmp_46.with_mut(|__v: &mut Stream| __v.put(__tmp_60));
                        (__tmp_46).clone()
                    }
                },
                {
                    ({
                        __normal_iterator_operator_Minus_25(
                            LvalueRef::bind(j.as_pointer()),
                            LvalueRef::bind(i.as_pointer()),
                        )
                    }) as i64
                },
            ) {
                (__tmp_45, mut __tmp_61) => {
                    __tmp_45.with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                    (__tmp_45).clone()
                }
            },
            {
                ({
                    __normal_iterator_operator_Minus_26(
                        LvalueRef::bind(i.as_pointer()),
                        LvalueRef::bind(j.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_44, mut __tmp_62) => {
                __tmp_44.with_mut(|__v: &mut Stream| __v.put(__tmp_62));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_63: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_63,
                CxxVector::construct(
                    __tmp_63.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            test_0(ParameterObject::bind(__tmp_63.as_pointer()))
        }
    };
    {
        temporary!(__tmp_64: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_64 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            test_9(ParameterObject::bind(__tmp_64.as_pointer()))
        }
    };
    {
        temporary!(__tmp_66: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_65: Value<CxxVector<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_65,
                CxxVector::construct(
                    __tmp_65.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_66 = Rc::new(RefCell::new(Box::<[_]>::from([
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
                                {
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                },
                            ])))
                        )
                        .decay(),
                        3
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            test_18(ParameterObject::bind(__tmp_65.as_pointer()))
        }
    };
    0
}
pub fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_30(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_31(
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
pub fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_33(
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
pub fn allocator_construct_34(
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
pub fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_36(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn __normal_iterator_operator_ExclaimEqual_1(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !(Cpp17EqualityComparable::is_equal(
        ((a).clone()).bind_lvalue_const(),
        ((b).clone()).bind_lvalue_const(),
    ));
}
pub fn __normal_iterator_operator_ExclaimEqual_10(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !(Cpp17EqualityComparable::is_equal(
        ((a).clone()).bind_lvalue_const(),
        ((b).clone()).bind_lvalue_const(),
    ));
}
pub fn __normal_iterator_operator_ExclaimEqual_19(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !(Cpp17EqualityComparable::is_equal(
        ((a).clone()).bind_lvalue_const(),
        ((b).clone()).bind_lvalue_const(),
    ));
}
pub fn __normal_iterator_operator_Less_2(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_8(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Less_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_7(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Less_11(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_17(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Less_12(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_16(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Less_20(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_26(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Less_21(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_25(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        < 0_i64;
}
pub fn __normal_iterator_operator_Greater_4(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_8(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        > 0_i64;
}
pub fn __normal_iterator_operator_Greater_13(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_17(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        > 0_i64;
}
pub fn __normal_iterator_operator_Greater_22(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_26(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        > 0_i64;
}
pub fn __normal_iterator_operator_LessEqual_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_8(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        <= 0_i64;
}
pub fn __normal_iterator_operator_LessEqual_14(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_17(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        <= 0_i64;
}
pub fn __normal_iterator_operator_LessEqual_23(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_26(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        <= 0_i64;
}
pub fn __normal_iterator_operator_GreaterEqual_6(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_7(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        >= 0_i64;
}
pub fn __normal_iterator_operator_GreaterEqual_15(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_16(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        >= 0_i64;
}
pub fn __normal_iterator_operator_GreaterEqual_24(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({
        __normal_iterator_operator_Minus_25(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    }) as i64)
        >= 0_i64;
}
pub fn __normal_iterator_operator_Minus_7(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_69,
                Constructor::construct(__tmp_69.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_68,
                Constructor::construct(__tmp_68.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_67,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_69.as_pointer()).bind_lvalue_const(),
                        ((__tmp_67).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_8(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_72,
                Constructor::construct(__tmp_72.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_71,
                Constructor::construct(__tmp_71.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_70,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_70).clone()).bind_lvalue_const(),
                        (__tmp_72.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_16(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_74: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_75,
                Constructor::construct(__tmp_75.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_74,
                Constructor::construct(__tmp_74.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_73,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_75.as_pointer()).bind_lvalue_const(),
                        ((__tmp_73).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_17(
    a: LvalueRef<Const<RandomAccessIterator<i8>>>,
    b: LvalueRef<Const<RandomAccessIterator<i8>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_77: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_78,
                Constructor::construct(__tmp_78.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_77,
                Constructor::construct(__tmp_77.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_76,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_76).clone()).bind_lvalue_const(),
                        (__tmp_78.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_25(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_80: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_81,
                Constructor::construct(__tmp_81.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_80,
                Constructor::construct(__tmp_80.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_79,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        (__tmp_81.as_pointer()).bind_lvalue_const(),
                        ((__tmp_79).clone()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __normal_iterator_operator_Minus_26(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_83: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_84,
                Constructor::construct(__tmp_84.as_pointer(), (((b).clone()).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_83,
                Constructor::construct(__tmp_83.as_pointer(), (((a).clone()).bind_lvalue_const(),))
            ),)
            {
                (__tmp_82,) => {
                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                    Subtraction::subtraction(
                        __r.as_pointer(),
                        ((__tmp_82).clone()).bind_lvalue_const(),
                        (__tmp_84.as_pointer()).bind_lvalue_const(),
                    );
                    __r.as_pointer().read()
                }
            }
        }
    };
}
pub fn __cpp2rust_init_globals() {}
