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
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl P {
    pub fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.a) } < { o.with(|__s| __s.a) });
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ this.with(|__s| __s.a) } == { o.with(|__s| __s.a) });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<P>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, n).write(field!(_a0, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, a).write(0_i32);
        field!(this, n).write(vec![0]);
    }
}
pub fn pr_1(mut t: Ptr<i8>, c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = c.const_cast();
    printf!(b"%s:", (t).clone());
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
            printf!(b" %d", ((x.read()) as i32));
        }
    }
    printf!(b"\n");
}
pub fn odd_2(mut x: i32) -> bool {
    return ((x % 2) != 0);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([
                1, 2, 3, 4, 5, 6, 7, 8, 9, 10,
            ]))))
            .decay()),
            10
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_1, {
                    let __n: Value<isize> = Rc::new(RefCell::new((3_isize)));
                    Addition::addition(
                        (__tmp_1.as_pointer()),
                        (temporary!(__tmp_2 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_3 = Rc::new(RefCell::new((*v.borrow()).end())));
                rotate_3(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_0.as_pointer()),
                    ParameterObject::bind(__tmp_1.as_pointer()),
                    ParameterObject::bind(__tmp_3.as_pointer()),
                )
            });
        }
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"rot"),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    object!(m, (RandomAccessIterator<i32>), |m| {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_4 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_5 = Rc::new(RefCell::new((*v.borrow()).end())));
            partition_4(
                m.clone(),
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                FnPtr::<fn(i32) -> bool>::new(odd_2),
            )
        })
    });
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ((match (temporary!(
                __tmp_7 = Rc::new(RefCell::new((*v.borrow()).begin()))
            ),)
            {
                (__tmp_6,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (m.as_pointer()).bind_lvalue_const(),
                            ((__tmp_6).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32)
        )
    };
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(__tmp_8 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_9 = Rc::new(RefCell::new((*v.borrow()).end()))))
                .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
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
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_10 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(__tmp_11 = Rc::new(RefCell::new((*v.borrow()).end())));
                stable_partition_5(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                    FnPtr::<fn(i32) -> bool>::new(odd_2),
                )
            });
        }
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"sp"),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_12 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_13 = Rc::new(RefCell::new((*v.borrow()).end())));
            make_heap_6(
                ParameterObject::bind(__tmp_12.as_pointer()),
                ParameterObject::bind(__tmp_13.as_pointer()),
            )
        })
    };
    CxxVector::push_back((v.as_pointer()).bind_lvalue(), (42));
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_15 = Rc::new(RefCell::new((*v.borrow()).end())));
            push_heap_7(
                ParameterObject::bind(__tmp_14.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", (({ (*v.borrow()).front() }).read()));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_16 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_17 = Rc::new(RefCell::new((*v.borrow()).end())));
            pop_heap_8(
                ParameterObject::bind(__tmp_16.as_pointer()),
                ParameterObject::bind(__tmp_17.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", (({ (*v.borrow()).back() }).read()));
    CxxVector::pop_back((v.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_18 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_19 = Rc::new(RefCell::new((*v.borrow()).end())));
            sort_heap_9(
                ParameterObject::bind(__tmp_18.as_pointer()),
                ParameterObject::bind(__tmp_19.as_pointer()),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"heap"),
            LvalueRef::bind(v.as_pointer()),
        )
    });
    object!(a, (CxxVector<i32>), |a| CxxVector::construct(
        (a.clone()),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 3, 5, 7,])))).decay()),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut b, (CxxVector<i32>), |b| CxxVector::construct(
        (b),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([3, 4, 5, 6,])))).decay()),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(o, (CxxVector<i32>), |o| CxxVector::construct(
        (o.clone()),
        ()
    ));
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_20 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_21 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_22 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_23 = Rc::new(RefCell::new((b).end())));
            set_union_10(
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(o.as_pointer())) }),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"un"),
            LvalueRef::bind(o.as_pointer()),
        )
    });
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_24: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_24 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_25 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_26 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_27 = Rc::new(RefCell::new((b).end())));
            set_intersection_11(
                ParameterObject::bind(__tmp_24.as_pointer()),
                ParameterObject::bind(__tmp_25.as_pointer()),
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(o.as_pointer())) }),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"in"),
            LvalueRef::bind(o.as_pointer()),
        )
    });
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_28 = Rc::new(RefCell::new((*a.borrow()).begin())));
            temporary!(__tmp_29 = Rc::new(RefCell::new((*a.borrow()).end())));
            temporary!(__tmp_30 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((b).end())));
            merge_12(
                ParameterObject::bind(__tmp_28.as_pointer()),
                ParameterObject::bind(__tmp_29.as_pointer()),
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(o.as_pointer())) }),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"mg"),
            LvalueRef::bind(o.as_pointer()),
        )
    });
    CxxVector::clear((o.as_pointer()).bind_lvalue());
    {
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_32 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_33 = Rc::new(RefCell::new((*v.borrow()).end())));
            copy_if_13(
                ParameterObject::bind(__tmp_32.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
                ({ back_inserter_0(LvalueRef::bind(o.as_pointer())) }),
                FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                    {
                        return (x > 5);
                    }
                }),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"ci"),
            LvalueRef::bind(o.as_pointer()),
        )
    });
    let arr: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2])));
    let mut __do_while = true;
    'loop_: while __do_while
        || ({ next_permutation_14(arr.decay(), arr.decay().offset((3) as isize)) })
    {
        __do_while = false;
        printf!(
            b"%d%d%d ",
            (*arr.borrow())[(0) as usize],
            (*arr.borrow())[(1) as usize],
            (*arr.borrow())[(2) as usize]
        );
    }
    printf!(b"\n");
    object!(ps, (CxxVector<P>), |ps| {
        temporary!(__tmp_34: Value<Box<[ P ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (ps.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_34 = Rc::new(RefCell::new(Box::<[_]>::from([
                        P {
                            a: 3,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        },
                        P {
                            a: 1,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
                        },
                        P {
                            a: 2,
                            n: {
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            },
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
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_35 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_36 = Rc::new(RefCell::new((*ps.borrow()).end())));
            sort_15(
                ParameterObject::bind(__tmp_35.as_pointer()),
                ParameterObject::bind(__tmp_36.as_pointer()),
                {
                    FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(
                        |x: LvalueRef<Const<P>>, y: LvalueRef<Const<P>>| -> bool {
                            {
                                let x = x.const_cast();
                                let y = y.const_cast();
                                return ((*x.upgrade().deref()).n)
                                    .compare_chars(((*y.upgrade().deref()).n).chars())
                                    .is_gt();
                            }
                        },
                    )
                },
            )
        })
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> =
            Rc::new(RefCell::new((*ps.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((*ps.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%s", (field_ref!(p, n).decay()));
        }
    }
    object!(it, (RandomAccessIterator<P>), |it| {
        temporary!(__tmp_37: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_37 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_38 = Rc::new(RefCell::new((*ps.borrow()).end())));
            find_if_16(
                it.clone(),
                ParameterObject::bind(__tmp_37.as_pointer()),
                ParameterObject::bind(__tmp_38.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(|p: LvalueRef<Const<P>>| -> bool {
                    {
                        let p = p.const_cast();
                        return (p.with(|__s| __s.a) == 2);
                    }
                }),
            )
        })
    });
    printf!(
        b" %s\n",
        (field_ref!(
            Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer(),
            n
        )
        .decay())
    );
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_39 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_40, {
                let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                Addition::addition(
                    (__tmp_40.as_pointer()),
                    (temporary!(__tmp_41 = Rc::new(RefCell::new((*ps.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_42 = Rc::new(RefCell::new((*ps.borrow()).end())));
            partial_sort_17(
                ParameterObject::bind(__tmp_39.as_pointer()),
                ParameterObject::bind(__tmp_40.as_pointer()),
                ParameterObject::bind(__tmp_42.as_pointer()),
            )
        })
    };
    printf!(
        b"%s\n",
        (field_ref!(({ (*ps.borrow()).element((0_usize)) }), n).decay())
    );
    {
        temporary!(__tmp_45: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_44: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (ps.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_43,
                Constructor::construct(
                    (__tmp_43.as_pointer()),
                    ((temporary!(
                        __tmp_44,
                        ({
                            temporary!(__tmp_45 = Rc::new(RefCell::new((*ps.borrow()).begin())));
                            temporary!(__tmp_46 = Rc::new(RefCell::new((*ps.borrow()).end())));
                            remove_if_18(
                                __tmp_44.as_pointer(),
                                ParameterObject::bind(__tmp_45.as_pointer()),
                                ParameterObject::bind(__tmp_46.as_pointer()),
                                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(
                                    |p: LvalueRef<Const<P>>| -> bool {
                                        {
                                            let p = p.const_cast();
                                            return (p.with(|__s| __s.a) == 1);
                                        }
                                    },
                                ),
                            )
                        })
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_47,
                Constructor::construct(
                    (__tmp_47.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*ps.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    printf!(b"%zu\n", (*ps.borrow()).size());
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"hello")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_48: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_48 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay())))));
            temporary!(
                __tmp_49 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            reverse_19(
                ParameterObject::bind(__tmp_48.as_pointer()),
                ParameterObject::bind(__tmp_49.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_50: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_50 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay())))));
            temporary!(
                __tmp_51 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            temporary!(__tmp_52 = Rc::new(RefCell::new(('l' as i8))));
            temporary!(__tmp_53 = Rc::new(RefCell::new(('L' as i8))));
            replace_20(
                ParameterObject::bind(__tmp_50.as_pointer()),
                ParameterObject::bind(__tmp_51.as_pointer()),
                LvalueRef::bind(__tmp_52.as_pointer()),
                LvalueRef::bind(__tmp_53.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_56: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%s %d\n",
            (s.decay()),
            (({
                temporary!(
                    __tmp_54 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay()))))
                );
                temporary!(
                    __tmp_55 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (s.decay()).to_last()
                    )))
                );
                temporary!(__tmp_56 = Rc::new(RefCell::new(('L' as i8))));
                count_21(
                    ParameterObject::bind(__tmp_54.as_pointer()),
                    ParameterObject::bind(__tmp_55.as_pointer()),
                    LvalueRef::bind(__tmp_56.as_pointer()),
                )
            }) as i32)
        )
    };
    object!(j, (Vec<i8>), |j| {
        temporary!(__tmp_57: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_57 = Rc::new(RefCell::new((*ps.borrow()).begin())));
            temporary!(__tmp_58 = Rc::new(RefCell::new((*ps.borrow()).end())));
            temporary!(
                __tmp_59 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            );
            accumulate_22(
                j.clone(),
                ParameterObject::bind(__tmp_57.as_pointer()),
                ParameterObject::bind(__tmp_58.as_pointer()),
                ParameterObject::bind(__tmp_59.as_pointer()),
                {
                    FnPtr::<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>::new(
                        |__return: Ptr<Vec<i8>>,
                         acc: ParameterObject<Vec<i8>>,
                         p: LvalueRef<Const<P>>| {
                            {
                                let acc = acc.as_pointer();
                                let p = p.const_cast();
                                __return.write({
                                    let mut __s = ({ (*acc.upgrade().deref()).clone() });
                                    __s.append_chars(((*p.upgrade().deref()).n).chars());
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
    printf!(b"%s\n", (j.decay()));
    {
        temporary!(__tmp_61: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_60: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_62: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ({
                temporary!(
                    __tmp_60 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_61 = Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 8,])))
                        )
                        .decay()),
                        3
                    )))
                );
                min_23(ParameterObject::bind(__tmp_60.as_pointer()))
            }),
            ({
                temporary!(
                    __tmp_62 = Rc::new(RefCell::new(CxxInitializerList::new(
                        (temporary!(
                            __tmp_63 = Rc::new(RefCell::new(Box::<[_]>::from([4, 2, 8,])))
                        )
                        .decay()),
                        3
                    )))
                );
                max_24(ParameterObject::bind(__tmp_62.as_pointer()))
            }),
            (({
                temporary!(__tmp_64 = Rc::new(RefCell::new(15)));
                temporary!(__tmp_65 = Rc::new(RefCell::new(0)));
                temporary!(__tmp_66 = Rc::new(RefCell::new(10)));
                clamp_25(
                    LvalueRef::bind(__tmp_64.as_pointer()),
                    LvalueRef::bind(__tmp_65.as_pointer()),
                    LvalueRef::bind(__tmp_66.as_pointer()),
                )
            })
            .const_cast()
            .read())
        )
    };
    printf!(b"%d %d\n", ({ gcd_26(12, 18,) }), ({ lcm_27(4, 6,) }));
    object!(
        mm,
        (
            (
                Value<RandomAccessIterator<i32>>,
                Value<RandomAccessIterator<i32>>
            )
        ),
        |mm| {
            temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_67 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_68 = Rc::new(RefCell::new((*a.borrow()).end())));
                minmax_element_28(
                    mm.clone(),
                    ParameterObject::bind(__tmp_67.as_pointer()),
                    ParameterObject::bind(__tmp_68.as_pointer()),
                )
            })
        }
    );
    printf!(
        b"%d %d\n",
        ((Indirection::indirection(({ (*mm.borrow()).0.as_pointer() }).bind_lvalue_const()))
            .as_pointer()
            .read()),
        ((Indirection::indirection(({ (*mm.borrow()).1.as_pointer() }).bind_lvalue_const()))
            .as_pointer()
            .read())
    );
    {
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            ({
                temporary!(__tmp_69 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_70 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_71 = Rc::new(RefCell::new((b).begin())));
                inner_product_29(
                    ParameterObject::bind(__tmp_69.as_pointer()),
                    ParameterObject::bind(__tmp_70.as_pointer()),
                    ParameterObject::bind(__tmp_71.as_pointer()),
                    0,
                )
            }),
            (({
                temporary!(__tmp_72 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_73 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_74 = Rc::new(RefCell::new((b).begin())));
                equal_30(
                    ParameterObject::bind(__tmp_72.as_pointer()),
                    ParameterObject::bind(__tmp_73.as_pointer()),
                    ParameterObject::bind(__tmp_74.as_pointer()),
                )
            }) as i32),
            (({
                temporary!(__tmp_75 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_76 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_77 = Rc::new(RefCell::new(5)));
                binary_search_31(
                    ParameterObject::bind(__tmp_75.as_pointer()),
                    ParameterObject::bind(__tmp_76.as_pointer()),
                    LvalueRef::bind(__tmp_77.as_pointer()),
                )
            }) as i32)
        )
    };
    object!(
        er,
        (
            (
                Value<RandomAccessIterator<i32>>,
                Value<RandomAccessIterator<i32>>
            )
        ),
        |er| {
            temporary!(__tmp_78: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_79: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_80: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_78 = Rc::new(RefCell::new((*o.borrow()).begin())));
                temporary!(__tmp_79 = Rc::new(RefCell::new((*o.borrow()).end())));
                temporary!(__tmp_80 = Rc::new(RefCell::new(7)));
                equal_range_32(
                    er.clone(),
                    ParameterObject::bind(__tmp_78.as_pointer()),
                    ParameterObject::bind(__tmp_79.as_pointer()),
                    LvalueRef::bind(__tmp_80.as_pointer()),
                )
            })
        }
    );
    {
        temporary!(__tmp_81: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(
                    __tmp_81,
                    Constructor::construct(
                        (__tmp_81.as_pointer()),
                        (({ (*er.borrow()).0.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_82,
                    Constructor::construct(
                        (__tmp_82.as_pointer()),
                        (({ (*er.borrow()).1.as_pointer() }).bind_lvalue_const(),)
                    )
                );
                distance_33(
                    ParameterObject::bind(__tmp_81.as_pointer()),
                    ParameterObject::bind(__tmp_82.as_pointer()),
                )
            }) as i32)
        )
    };
    let mp: Value<Map<i32, (Value<i32>, Value<i32>)>> = Rc::new(RefCell::new(Map::new()));
    let _dtor_mp = DestroyGuard::new(&mp);
    {
        temporary!(__tmp_84: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_84 = Rc::new(RefCell::new(1))),) {
            (__tmp_83,) => ({ (*mp.borrow_mut()).subscript_move((__tmp_83), || 0_i32) }),
        }
        .write(2)
    };
    {
        temporary!(__tmp_86: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(__tmp_86 = Rc::new(RefCell::new(5))),) {
            (__tmp_85,) => ({ (*mp.borrow_mut()).subscript_move((__tmp_85), || 0_i32) }),
        }
        .write(6)
    };
    object!(
        mi,
        (BidirectionalIterator<(Value<i32>, Value<i32>)>),
        |mi| {
            temporary!(__tmp_87: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_88: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_87 = Rc::new(RefCell::new(Map::begin((mp.as_pointer())))));
                temporary!(__tmp_88 = Rc::new(RefCell::new(Map::end((mp.as_pointer())))));
                find_if_34(
                    mi.clone(),
                    ParameterObject::bind(__tmp_87.as_pointer()),
                    ParameterObject::bind(__tmp_88.as_pointer()),
                    {
                        FnPtr::<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>::new(
                            |p: LvalueRef<Const<(Value<i32>, Value<i32>)>>| -> bool {
                                {
                                    let p = p.const_cast();
                                    return ((*(*p.upgrade().deref()).1.borrow()) == 6);
                                }
                            },
                        )
                    },
                )
            })
        }
    );
    printf!(
        b"%d\n",
        (*(*Indirection::indirection((mi.as_pointer()).bind_lvalue_const())
            .as_pointer()
            .upgrade()
            .deref())
        .0
        .borrow())
    );
    {
        temporary!(__tmp_90: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<BidirectionalIterator<(Value<i32>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (*(*Indirection::indirection(
                (temporary!(
                    __tmp_89,
                    ({
                        temporary!(__tmp_90 = Rc::new(RefCell::new(Map::begin((mp.as_pointer())))));
                        next_35(
                            __tmp_89.as_pointer(),
                            ParameterObject::bind(__tmp_90.as_pointer()),
                            1_isize,
                        )
                    })
                ))
                .bind_lvalue_const()
            )
            .as_pointer()
            .upgrade()
            .deref())
            .1
            .borrow())
        )
    };
    object!(f, (CxxVector<i32>), |f| CxxVector::construct(
        (f.clone()),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_91: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_91 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_92 = Rc::new(RefCell::new(9)));
                fill_n_36(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_91.as_pointer()),
                    2,
                    LvalueRef::bind(__tmp_92.as_pointer()),
                )
            });
        }
    };
    let g: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_94: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_93, {
                let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                Addition::addition(
                    (__tmp_93.as_pointer()),
                    (temporary!(__tmp_94 = Rc::new(RefCell::new((*f.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_95 = Rc::new(RefCell::new((*f.borrow()).end())));
            generate_37(
                ParameterObject::bind(__tmp_93.as_pointer()),
                ParameterObject::bind(__tmp_95.as_pointer()),
                lambda!(
                    {
                        let g: Ptr<i32> = g.as_pointer();
                    },
                    || -> i32 {
                        return g.with_mut(|__v| __v.prefix_inc().clone());
                    }
                ),
            )
        })
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"fg"),
            LvalueRef::bind(f.as_pointer()),
        )
    });
    {
        temporary!(__tmp_96: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_96 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_97 = Rc::new(RefCell::new((*f.borrow()).end())));
                temporary!(__tmp_98 = Rc::new(RefCell::new((*f.borrow()).begin())));
                partial_sum_38(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_96.as_pointer()),
                    ParameterObject::bind(__tmp_97.as_pointer()),
                    ParameterObject::bind(__tmp_98.as_pointer()),
                )
            });
        }
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"ps"),
            LvalueRef::bind(f.as_pointer()),
        )
    });
    {
        temporary!(__tmp_99: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(__tmp_99 = Rc::new(RefCell::new((*f.borrow()).begin())));
                temporary!(__tmp_100 = Rc::new(RefCell::new((*f.borrow()).end())));
                is_sorted_39(
                    ParameterObject::bind(__tmp_99.as_pointer()),
                    ParameterObject::bind(__tmp_100.as_pointer()),
                )
            }) as i32)
        )
    };
    {
        temporary!(__tmp_101: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_103: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_101 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_102, {
                let __n: Value<isize> = Rc::new(RefCell::new((2_isize)));
                Addition::addition(
                    (__tmp_102.as_pointer()),
                    (temporary!(__tmp_103 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_104 = Rc::new(RefCell::new((*v.borrow()).end())));
            nth_element_40(
                ParameterObject::bind(__tmp_101.as_pointer()),
                ParameterObject::bind(__tmp_102.as_pointer()),
                ParameterObject::bind(__tmp_104.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", (({ (*v.borrow()).element((2_usize)) }).read()));
    {
        temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_105 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_106 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_107 = Rc::new(RefCell::new((b).begin())));
                swap_ranges_41(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_105.as_pointer()),
                    ParameterObject::bind(__tmp_106.as_pointer()),
                    ParameterObject::bind(__tmp_107.as_pointer()),
                )
            });
        }
    };
    ({
        pr_1(
            Ptr::<i8>::from_string_literal(b"sr"),
            LvalueRef::bind(a.as_pointer()),
        )
    });
    {
        temporary!(__tmp_108: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_110: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_111: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(__tmp_108 = Rc::new(RefCell::new((*a.borrow()).begin())));
                temporary!(__tmp_109 = Rc::new(RefCell::new((*a.borrow()).end())));
                temporary!(__tmp_110 = Rc::new(RefCell::new((b).begin())));
                temporary!(__tmp_111 = Rc::new(RefCell::new((b).end())));
                lexicographical_compare_42(
                    ParameterObject::bind(__tmp_108.as_pointer()),
                    ParameterObject::bind(__tmp_109.as_pointer()),
                    ParameterObject::bind(__tmp_110.as_pointer()),
                    ParameterObject::bind(__tmp_111.as_pointer()),
                )
            }) as i32)
        )
    };
    return 0;
}
pub fn advance_by_43(
    it: LvalueRef<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while (n > 0_i64) {
        'for_body: {
            PrefixIncrement::prefix_increment(((it).clone()).bind_lvalue()).as_pointer();
        }
        n.prefix_dec();
    }
    'loop_: while (n < 0_i64) {
        'for_body: {
            PrefixDecrement::prefix_decrement(((it).clone()).bind_lvalue()).as_pointer();
        }
        n.prefix_inc();
    }
}
pub fn advance_by_44(
    it: LvalueRef<RandomAccessIterator<i32>>,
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
pub fn advance_45(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_44(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag) });
}
pub fn advance_46(it: LvalueRef<BidirectionalIterator<(Value<i32>, Value<i32>)>>, mut n: i64) {
    let it = it.as_pointer();
    ({ advance_by_43(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag) });
}
pub fn distance_between_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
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
pub fn distance_33(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_112: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_113: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_112,
                Constructor::construct(
                    (__tmp_112.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_113,
                Constructor::construct(
                    (__tmp_113.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_47(
                ParameterObject::bind(__tmp_112.as_pointer()),
                ParameterObject::bind(__tmp_113.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn next_35(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    it: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    mut n: isize,
) {
    let it = it.as_pointer();
    ({ advance_46(LvalueRef::bind((it).clone()), (n as i64)) });
    Constructor::construct((__return.clone()), (((it).clone()).bind_rvalue(),));
    return;
}
pub fn find_if_16(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<P>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn find_if_34(
    __return: Ptr<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    first: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    last: ParameterObject<BidirectionalIterator<(Value<i32>, Value<i32>)>>,
    pred: FnPtr<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<(Value<i32>, Value<i32>)>>) -> bool>> =
        Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn count_21(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    value: LvalueRef<Const<i8>>,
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
                (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()) as i32)
            } == { ((value.read()) as i32) })
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn equal_30(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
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
pub fn copy_if_13(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    pred: FnPtr<fn(i32) -> bool>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                (*pred.borrow()).call(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                )
            }) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(out.as_pointer()),
                );
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn swap_ranges_41(
    __return: Ptr<RandomAccessIterator<i32>>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            swap(
                ((Indirection::indirection(((first1).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue(),
                ((Indirection::indirection(((first2).clone()).bind_lvalue_const())).as_pointer())
                    .bind_lvalue(),
            );
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first2).clone()).bind_rvalue(),));
    return;
}
pub fn replace_20(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    old_value: LvalueRef<Const<i8>>,
    new_value: LvalueRef<Const<i8>>,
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
            if ({
                (((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()) as i32)
            } == { ((old_value.read()) as i32) })
            {
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write((new_value.read()));
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn fill_n_36(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let value = value.const_cast();
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .write((value.read()));
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn generate_37(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    gen_: FnPtr<fn() -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let gen_: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(gen_));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({ (*gen_.borrow()).call() }).clone();
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn remove_if_18(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<P>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    })) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        out,
        (RandomAccessIterator<P>),
        |out| Constructor::construct((out.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                (*pred.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            }) {
                assign!(
                    *(Indirection::indirection((out.as_pointer()).bind_lvalue_const()))
                        .as_pointer() = RvalueRef(
                        *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer()
                    )
                );
                PrefixIncrement::prefix_increment((out.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn reverse_48(mut first: Ptr<i32>, mut last: Ptr<i32>) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        last.prefix_dec();
        if ({ (first).clone() } == { (last).clone() }) {
            return;
        }
        swap(
            ((first).clone()).bind_lvalue(),
            ((last).clone()).bind_lvalue(),
        );
        first.prefix_inc();
    }
}
pub fn reverse_19(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        swap(
            ((Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer())
                .bind_lvalue(),
            ((Indirection::indirection(((last).clone()).bind_lvalue_const())).as_pointer())
                .bind_lvalue(),
        );
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn rotate_3(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(write, (RandomAccessIterator<i32>), |write| {
        Constructor::construct((write.clone()), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, (RandomAccessIterator<i32>), |next_read| {
        Constructor::construct(
            (next_read.clone()),
            (((first).clone()).bind_lvalue_const(),),
        )
    });
    {
        object!(read, (RandomAccessIterator<i32>), |read| {
            Constructor::construct((read.clone()), (((middle).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (read.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (write.as_pointer()).bind_lvalue_const(),
                    (next_read.as_pointer()).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                swap(
                    ((Indirection::indirection((write.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue(),
                    ((Indirection::indirection((read.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_114: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_115: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_116: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(
                    __tmp_114,
                    Constructor::construct(
                        (__tmp_114.as_pointer()),
                        ((write.as_pointer()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_115,
                    Constructor::construct(
                        (__tmp_115.as_pointer()),
                        ((next_read.as_pointer()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_116,
                    Constructor::construct(
                        (__tmp_116.as_pointer()),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                rotate_3(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_114.as_pointer()),
                    ParameterObject::bind(__tmp_115.as_pointer()),
                    ParameterObject::bind(__tmp_116.as_pointer()),
                )
            });
        }
    };
    Constructor::construct((__return.clone()), ((write.as_pointer()).bind_rvalue(),));
    return;
}
pub fn partition_4(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        pred.call(
            ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()),
        )
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                pred.call(
                    ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                )
            }) {
                swap(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue(),
                    ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer())
                    .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn stable_partition_5(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        pred.call(
            ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()),
        )
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it.clone()), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ({
                pred.call(
                    ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                )
            }) {
                object!(next, (RandomAccessIterator<i32>), |next| {
                    Constructor::construct((next.clone()), ((it.as_pointer()).bind_lvalue_const(),))
                });
                PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
                {
                    temporary!(__tmp_117: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_118: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_119: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        let __v: Value<RandomAccessIterator<i32>> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        ({
                            temporary!(
                                __tmp_117,
                                Constructor::construct(
                                    (__tmp_117.as_pointer()),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_118,
                                Constructor::construct(
                                    (__tmp_118.as_pointer()),
                                    ((it.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_119,
                                Constructor::construct(
                                    (__tmp_119.as_pointer()),
                                    ((next.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            rotate_3(
                                __v.as_pointer(),
                                ParameterObject::bind(__tmp_117.as_pointer()),
                                ParameterObject::bind(__tmp_118.as_pointer()),
                                ParameterObject::bind(__tmp_119.as_pointer()),
                            )
                        });
                    }
                };
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_until_49(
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
pub fn is_sorted_39(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_121: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_122: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_120: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_120,
                ({
                    temporary!(
                        __tmp_121,
                        Constructor::construct(
                            (__tmp_121.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_122,
                        Constructor::construct(
                            (__tmp_122.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    is_sorted_until_49(
                        __tmp_120.as_pointer(),
                        ParameterObject::bind(__tmp_121.as_pointer()),
                        ParameterObject::bind(__tmp_122.as_pointer()),
                    )
                })
            ))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn lower_bound_50(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_123: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_124: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_123,
                Constructor::construct(
                    (__tmp_123.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_124,
                Constructor::construct(
                    (__tmp_124.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_33(
                ParameterObject::bind(__tmp_123.as_pointer()),
                ParameterObject::bind(__tmp_124.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_45(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if ({
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
        } < { (value.read()) })
        {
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
pub fn upper_bound_51(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_125: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_126: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_125,
                Constructor::construct(
                    (__tmp_125.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_126,
                Constructor::construct(
                    (__tmp_126.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_33(
                ParameterObject::bind(__tmp_125.as_pointer()),
                ParameterObject::bind(__tmp_126.as_pointer()),
            )
        })
    };
    'loop_: while (n > 0_isize) {
        let mut half: isize = (n / 2_isize);
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle.clone()), (((first).clone()).bind_lvalue_const(),))
        });
        ({ advance_45(LvalueRef::bind(middle.as_pointer()), (half as i64)) });
        if ({ (value.read()) } < {
            ((Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
        }) {
            n = half;
        } else {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= (half + 1_isize);
        }
    }
    Constructor::construct((__return.clone()), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn equal_range_32(
    __return: Ptr<(
        Value<RandomAccessIterator<i32>>,
        Value<RandomAccessIterator<i32>>,
    )>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    __return .write ( { temporary!(__tmp_127: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_128: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_129: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_130: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { temporary!(__tmp_127, Constructor::construct((__tmp_127.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_128, Constructor::construct((__tmp_128.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); lower_bound_50 ( __v.as_pointer() , ParameterObject::bind(__tmp_127.as_pointer()) , ParameterObject::bind(__tmp_128.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ))), Rc::new(RefCell::new(({ let __v: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); ( { temporary!(__tmp_129, Constructor::construct((__tmp_129.as_pointer()), (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_130, Constructor::construct((__tmp_130.as_pointer()), (((last ).clone()).bind_lvalue_const(),)) ); upper_bound_51 ( __v.as_pointer() , ParameterObject::bind(__tmp_129.as_pointer()) , ParameterObject::bind(__tmp_130.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) } ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } )))) } ) ;
    return;
}
pub fn binary_search_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_131: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_132: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_131,
                Constructor::construct(
                    (__tmp_131.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_132,
                Constructor::construct(
                    (__tmp_132.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_50(
                it.clone(),
                ParameterObject::bind(__tmp_131.as_pointer()),
                ParameterObject::bind(__tmp_132.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({ (value.read()) } < {
        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
            .as_pointer()
            .read())
    }));
}
pub fn merge_12(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            ((first1).clone()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        )) && (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(out.as_pointer()),
        );
    }
    return (*out.borrow()).clone();
}
pub fn set_union_10(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            ((first1).clone()).bind_lvalue_const(),
            ((last1).clone()).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            ((first2).clone()).bind_lvalue_const(),
            ((last2).clone()).bind_lvalue_const(),
        )) && (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first2 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            if (NotEqualComparable::is_not_equal(
                ((first2).clone()).bind_lvalue_const(),
                ((last2).clone()).bind_lvalue_const(),
            )) && (!(((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())))
            {
                PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(out.as_pointer()),
        );
    }
    return (*out.borrow()).clone();
}
pub fn set_intersection_11(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    let last2 = last2.as_pointer();
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        ((first2).clone()).bind_lvalue_const(),
        ((last2).clone()).bind_lvalue_const(),
    )) {
        if (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()))
        {
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
        } else if (((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
            .as_pointer()
            .read())
            < ((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .read()))
        {
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection(((first1 ).clone()).bind_lvalue_const())).as_pointer() ) , ) ;
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
            PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
    }
    return (*out.borrow()).clone();
}
pub fn push_heap_7(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut child: isize = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } - 1_isize);
    'loop_: while (child > 0_isize) {
        let mut parent: isize = ((child - 1_isize) / 2_isize);
        if !(({
            let __n: Value<isize> = Rc::new(RefCell::new((parent)));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .read())
            < ({
                let __n: Value<isize> = Rc::new(RefCell::new((child)));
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
                let __n: Value<isize> = Rc::new(RefCell::new((parent)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
            ({
                let __n: Value<isize> = Rc::new(RefCell::new((child)));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub fn sift_down_52(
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
pub fn sift_down_53(first: ParameterObject<RandomAccessIterator<P>>, mut parent: i64, mut n: i64) {
    let first = first.as_pointer();
    'loop_: while true {
        let mut child: i64 = ((2_i64 * parent) + 1_i64);
        if (child >= n) {
            return;
        }
        if ((child + 1_i64) < n)
            && ({
                P::operator_lt(
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                    LvalueRef::bind({
                        let __n: Value<isize> = Rc::new(RefCell::new(((child + 1_i64) as isize)));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            P::operator_lt(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((parent as isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child as isize)));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        }) {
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
pub fn pop_heap_8(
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
            temporary!(__tmp_133: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_133,
                    Constructor::construct(
                        (__tmp_133.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_52(
                    ParameterObject::bind(__tmp_133.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                )
            })
        };
    }
}
pub fn pop_heap_54(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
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
            temporary!(__tmp_134: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_134,
                    Constructor::construct(
                        (__tmp_134.as_pointer()),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                sift_down_53(
                    ParameterObject::bind(__tmp_134.as_pointer()),
                    ((n - n) as i64),
                    (n as i64),
                )
            })
        };
    }
}
pub fn make_heap_6(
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
                temporary!(__tmp_135: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_135,
                        Constructor::construct(
                            (__tmp_135.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_52(
                        ParameterObject::bind(__tmp_135.as_pointer()),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub fn make_heap_55(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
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
                temporary!(__tmp_136: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_136,
                        Constructor::construct(
                            (__tmp_136.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    sift_down_53(
                        ParameterObject::bind(__tmp_136.as_pointer()),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub fn sort_heap_9(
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
                temporary!(__tmp_137: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_138: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_137,
                        Constructor::construct(
                            (__tmp_137.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_138,
                        Constructor::construct(
                            (__tmp_138.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_8(
                        ParameterObject::bind(__tmp_137.as_pointer()),
                        ParameterObject::bind(__tmp_138.as_pointer()),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_heap_56(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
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
                temporary!(__tmp_139: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_140: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_139,
                        Constructor::construct(
                            (__tmp_139.as_pointer()),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_140,
                        Constructor::construct(
                            (__tmp_140.as_pointer()),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_54(
                        ParameterObject::bind(__tmp_139.as_pointer()),
                        ParameterObject::bind(__tmp_140.as_pointer()),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_15(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>> =
        Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_141: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_141,
                Constructor::construct(
                    (__tmp_141.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_142,
                Constructor::construct(
                    (__tmp_142.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new((*comp.borrow()).copy_from()))).as_pointer())
                .bind_parameter_object(),
        )
    };
}
pub fn partial_sort_17(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_143: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_144: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_143,
                Constructor::construct(
                    (__tmp_143.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_144,
                Constructor::construct(
                    (__tmp_144.as_pointer()),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_55(
                ParameterObject::bind(__tmp_143.as_pointer()),
                ParameterObject::bind(__tmp_144.as_pointer()),
            )
        })
    };
    {
        object!(it, (RandomAccessIterator<P>), |it| Constructor::construct(
            (it.clone()),
            (((middle).clone()).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    P::operator_lt(
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    swap(
                        ((Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer())
                        .bind_lvalue(),
                        ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer())
                        .bind_lvalue(),
                    );
                    {
                        temporary!(__tmp_145: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        ({
                            temporary!(
                                __tmp_145,
                                Constructor::construct(
                                    (__tmp_145.as_pointer()),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            sift_down_53(
                                ParameterObject::bind(__tmp_145.as_pointer()),
                                (({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64),
                                (({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64),
                            )
                        })
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_146: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_147: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_146,
                Constructor::construct(
                    (__tmp_146.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_147,
                Constructor::construct(
                    (__tmp_147.as_pointer()),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_56(
                ParameterObject::bind(__tmp_146.as_pointer()),
                ParameterObject::bind(__tmp_147.as_pointer()),
            )
        })
    };
}
pub fn nth_element_40(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let nth = nth.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_148: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_149: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_148,
                Constructor::construct(
                    (__tmp_148.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_149,
                Constructor::construct(
                    (__tmp_149.as_pointer()),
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
            let __at = |__i: isize| -> Ptr<i32> {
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
pub fn min_23(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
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
pub fn max_24(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = list.as_pointer();
    let mut result: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
    {
        let mut it: Ptr<i32> = ({ (*list.upgrade().deref()).begin() });
        'loop_: while ({ (it).clone() } != { ({ (*list.upgrade().deref()).end() }) }) {
            'for_body: {
                if ({ (result.read()) } < { (it.read()) }) {
                    result = (it).clone();
                }
            }
            it.prefix_inc();
        }
    }
    return (result.read());
}
pub fn clamp_25(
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
pub fn minmax_element_28(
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
pub fn lexicographical_compare_42(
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
pub fn next_permutation_14(mut first: Ptr<i32>, mut last: Ptr<i32>) -> bool {
    if ({ (first).clone() } == { (last).clone() }) {
        return false;
    }
    let mut i: Ptr<i32> = (last).clone();
    i.prefix_dec();
    'loop_: while ({ (i).clone() } != { (first).clone() }) {
        let mut next: Ptr<i32> = (i).clone();
        i.prefix_dec();
        if ({ (i.read()) } < { (next.read()) }) {
            let mut j: Ptr<i32> = (last).clone();
            j.prefix_dec();
            'loop_: while !({ (i.read()) } < { (j.read()) }) {
                j.prefix_dec();
            }
            swap(((i).clone()).bind_lvalue(), ((j).clone()).bind_lvalue());
            ({ reverse_48((next).clone(), (last).clone()) });
            return true;
        }
    }
    ({ reverse_48((first).clone(), (last).clone()) });
    return false;
}
pub fn accumulate_22(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    init: ParameterObject<Vec<i8>>,
    op: FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let init = init.as_pointer();
    let op: Value<FnPtr<fn(Ptr<Vec<i8>>, ParameterObject<Vec<i8>>, LvalueRef<Const<P>>)>> =
        Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_151: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_150: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    init.write(
                        (temporary!(
                            __tmp_150,
                            ({
                                temporary!(
                                    __tmp_151 = Rc::new(RefCell::new(
                                        init.with_mut(|__v: &mut Vec<i8>| __v.take_chars())
                                    ))
                                );
                                (*op.borrow()).call(
                                    __tmp_150.as_pointer(),
                                    ParameterObject::bind(__tmp_151.as_pointer()),
                                    LvalueRef::bind(
                                        (Indirection::indirection(
                                            ((first).clone()).bind_lvalue_const(),
                                        ))
                                        .as_pointer(),
                                    ),
                                )
                            })
                        ))
                        .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write(init.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    return;
}
pub fn inner_product_29(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = (init
                + (((Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
                    * ((Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read())));
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn partial_sum_38(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
        return;
    }
    let mut sum: i32 = ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
        .as_pointer()
        .read());
    (Indirection::indirection(((out).clone()).bind_lvalue_const()))
        .as_pointer()
        .write(sum);
    PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = (sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(sum);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn gcd_26(mut m: i32, mut n: i32) -> i32 {
    let mut a: i32 = if (m < 0) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if (n < 0) { -(n as i32) } else { (n as i32) };
    'loop_: while (b != 0) {
        let mut rest: i32 = (a % b);
        a = b;
        b = rest;
    }
    return a;
}
pub fn lcm_27(mut m: i32, mut n: i32) -> i32 {
    if (m == 0) || (n == 0) {
        return 0;
    }
    let mut a: i32 = if (m < 0) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if (n < 0) { -(n as i32) } else { (n as i32) };
    return ((a / ({ gcd_26(a, b) })) * b);
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        P::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()).clone());
    }
}
pub fn __cpp2rust_init_globals() {}
