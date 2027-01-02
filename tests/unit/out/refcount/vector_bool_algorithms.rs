extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn algorithms_0() {
    object!(v, CxxVector<bool>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([true, false, true, true,])))).decay(),
            4
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(w, CxxVector<bool>, |w| CxxVector::construct(
        w.clone(),
        (4_usize,)
    ));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_0 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                    .bind_parameter_object();
                let __last = (temporary!(__tmp_1 = Rc::new(RefCell::new((*v.borrow()).end()))))
                    .bind_parameter_object();
                let __out = (temporary!(__tmp_2 = Rc::new(RefCell::new((*w.borrow()).begin()))))
                    .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct(__v.as_pointer(), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %td\n",
            (Cpp17EqualityComparable::is_equal(
                (v.as_pointer()).bind_lvalue_const(),
                (w.as_pointer()).bind_lvalue_const()
            )) as i32,
            {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    (temporary!(__tmp_3, {
                        let __it =
                            (temporary!(__tmp_4 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_parameter_object();
                        let __last =
                            (temporary!(__tmp_5 = Rc::new(RefCell::new((*v.borrow()).end()))))
                                .bind_parameter_object();
                        let __value = <bool>::reference_from(false);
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
                            __tmp_3.as_pointer(),
                            (__it.as_pointer().bind_rvalue(),),
                        );
                    }))
                    .bind_lvalue_const(),
                    (temporary!(__tmp_6 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                        .bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        )
    };
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_7 = Rc::new(RefCell::new((*v.borrow()).begin())));
                temporary!(
                    __tmp_8,
                    match (temporary!(
                        __tmp_10 = Rc::new(RefCell::new((*v.borrow()).begin()))
                    ),)
                    {
                        (__tmp_9,) => {
                            {
                                let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                                Addition::addition(
                                    __tmp_8.as_pointer(),
                                    ((__tmp_9).clone()).bind_lvalue_const(),
                                    __n.as_pointer().bind_lvalue_const(),
                                )
                            }
                        }
                    }
                );
                temporary!(__tmp_11 = Rc::new(RefCell::new((*w.borrow()).end())));
                copy_backward_1(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                    ParameterObject::bind(__tmp_8.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                )
            };
        }
    };
    printf!(
        b"%d%d%d%d\n",
        (({ (*w.borrow()).element(0_usize) }).read()) as i32,
        (({ (*w.borrow()).element(1_usize) }).read()) as i32,
        (({ (*w.borrow()).element(2_usize) }).read()) as i32,
        (({ (*w.borrow()).element(3_usize) }).read()) as i32
    );
    object!(mut f, CxxVector<bool>, |f| CxxVector::construct(
        f,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([false,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%td\n", {
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                (temporary!(__tmp_12, {
                    temporary!(__tmp_13 = Rc::new(RefCell::new((*v.borrow()).begin())));
                    temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).end())));
                    temporary!(__tmp_15 = Rc::new(RefCell::new((f).begin())));
                    temporary!(__tmp_16 = Rc::new(RefCell::new((f).end())));
                    find_first_of_2(
                        __tmp_12.as_pointer(),
                        ParameterObject::bind(__tmp_13.as_pointer()),
                        ParameterObject::bind(__tmp_14.as_pointer()),
                        ParameterObject::bind(__tmp_15.as_pointer()),
                        ParameterObject::bind(__tmp_16.as_pointer()),
                    )
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_17 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                    .bind_lvalue_const(),
            );
            __r.as_pointer().read()
        })
    };
    {
        vector_flip_3(LvalueRef::bind(w.as_pointer()))
    };
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(__tmp_18 = Rc::new(RefCell::new((*w.borrow()).begin()))))
                .bind_parameter_object();
            let __last = (temporary!(__tmp_19 = Rc::new(RefCell::new((*w.borrow()).end()))))
                .bind_parameter_object();
            let __value = <bool>::reference_from(true);
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <bool as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        }
    };
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<bool > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%td\n", {
            temporary!(__tmp_20 = Rc::new(RefCell::new((*w.borrow()).begin())));
            temporary!(__tmp_21 = Rc::new(RefCell::new((*w.borrow()).end())));
            temporary!(__tmp_22 = Rc::new(RefCell::new(true)));
            count_4(
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
                LvalueRef::bind(__tmp_22.as_pointer()),
            )
        })
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        algorithms_0()
    };
    0
}
pub fn find_first_of_2(
    __return: Ptr<RandomAccessIterator<bool>>,
    first1: ParameterObject<RandomAccessIterator<bool>>,
    last1: ParameterObject<RandomAccessIterator<bool>>,
    first2: ParameterObject<RandomAccessIterator<bool>>,
    last2: ParameterObject<RandomAccessIterator<bool>>,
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
                object!(it, RandomAccessIterator<bool>, |it| Constructor::construct(
                    it.clone(),
                    (((first2).clone()).bind_lvalue_const(),)
                ));
                'loop_: while NotEqualComparable::is_not_equal(
                    (it.as_pointer()).bind_lvalue_const(),
                    ((last2).clone()).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if {
                            temporary!(__tmp_23: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            temporary!(__tmp_24: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                            {
                                temporary!(
                                    __tmp_23 = Rc::new(RefCell::new(
                                        Indirection::indirection(
                                            (it.as_pointer()).bind_lvalue_const()
                                        )
                                        .as_pointer()
                                    ))
                                );
                                _Bit_reference_operator_EqualEqual_5(
                                    LvalueRef::bind(temporary!(
                                        __tmp_24 = Rc::new(RefCell::new(
                                            Indirection::indirection(
                                                ((first1).clone()).bind_lvalue_const()
                                            )
                                            .as_pointer()
                                        ))
                                    )),
                                    LvalueRef::bind(__tmp_23.as_pointer()),
                                )
                            }
                        } {
                            Constructor::construct(
                                __return.clone(),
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
    Constructor::construct(__return.clone(), (((last1).clone()).bind_rvalue(),));
    return;
}
pub fn count_4(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
    value: LvalueRef<Const<bool>>,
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
            if {
                ((Indirection::indirection(((first).clone()).bind_lvalue_const()).as_pointer())
                    .read()) as i32
            } == { (value.read()) as i32 }
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn copy_backward_1(
    __return: Ptr<RandomAccessIterator<bool>>,
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
    out: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        {
            temporary!(__tmp_26: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_26 = Rc::new(RefCell::new(
                        Indirection::indirection(
                            (PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue())
                                .as_pointer())
                            .bind_lvalue_const()
                        )
                        .as_pointer()
                    ))
                ),
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        Indirection::indirection(
                            (PrefixDecrement::prefix_decrement(((out).clone()).bind_lvalue())
                                .as_pointer())
                            .bind_lvalue_const()
                        )
                        .as_pointer()
                    ))
                ),
            ) {
                (__tmp_25, __tmp_27) => {
                    (*__tmp_27.upgrade().deref()).write((*__tmp_25.upgrade().deref()).read());
                    { (*__tmp_27.upgrade().deref()).clone() }
                }
            }
        };
    }
    Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_9(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(false);
        __p
    };
}
pub fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn vector_flip_3(self_: LvalueRef<CxxVector<bool>>) {
    let self_ = self_.as_pointer();
    {
        let mut i: usize = 0_usize;
        'loop_: while { i } < { (*self_.upgrade().deref()).size() } {
            'for_body: {
                {
                    temporary!(__tmp_31: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    match (
                        { !(({ (*self_.upgrade().deref()).element(i) }).read()) },
                        temporary!(
                            __tmp_31 =
                                Rc::new(RefCell::new({ (*self_.upgrade().deref()).element(i) }))
                        ),
                    ) {
                        (mut __tmp_29, __tmp_30) => {
                            (*__tmp_30.upgrade().deref()).write(__tmp_29);
                            { (*__tmp_30.upgrade().deref()).clone() }
                        }
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn _Bit_reference_operator_EqualEqual_5(
    self_: LvalueRef<Const<Ptr<bool>>>,
    other: LvalueRef<Const<Ptr<bool>>>,
) -> bool {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    return { ((*self_.upgrade().deref()).read()) as i32 } == {
        ((*other.upgrade().deref()).read()) as i32
    };
}
pub fn __cpp2rust_init_globals() {}
