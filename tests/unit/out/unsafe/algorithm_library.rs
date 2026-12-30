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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = (container.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = (container.as_ptr() as *mut CxxVector<i32>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct P {
    pub a: i32,
    pub n: Vec<libc::c_char>,
}
impl P {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).a) < ((*o).a));
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<P>>) -> bool {
        let this = (this.as_ptr() as *const P);
        let o = (o.as_ptr() as *const P);
        return (((*this).a) == ((*o).a));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<P>) {
        let _a0 = (_a0.as_ptr() as *mut P);
        (&raw mut (*this).a).write((*_a0).a);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(0_i32);
        (&raw mut (*this).n).write(vec![0]);
    }
}
pub unsafe fn pr_1(mut t: *const libc::c_char, c: LvalueRef<Const<CxxVector<i32>>>) {
    let c = (c.as_ptr() as *const CxxVector<i32>);
    libc::printf(c"%s:".as_ptr() as *const libc::c_char, (t));
    {
        let mut __begin0: RandomAccessIterator<i32> = (*c).begin();
        let mut __end0: RandomAccessIterator<i32> = (*c).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin0).bind_lvalue(),
            (&mut __end0).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin0).bind_lvalue_const()))
                .as_ptr() as *const i32));
            libc::printf(c" %d".as_ptr() as *const libc::c_char, ((*x) as i32));
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
}
pub unsafe fn odd_2(mut x: i32) -> bool {
    return (((x) % (2)) != (0));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        ((&mut (CxxInitializerList::new(
            (&mut ([1, 2, 3, 4, 5, 6, 7, 8, 9, 10,]) as *const i32),
            10
        )))
            .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_0 = (v).begin());
                temporary!(
                    __tmp_1,
                    Addition::addition(
                        (&raw mut __tmp_1),
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_2 = (v).end());
                rotate_3(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_0),
                    ParameterObject::bind(&mut __tmp_1),
                    ParameterObject::bind(&mut __tmp_2),
                )
            });
        }
    };
    pr_1(c"rot".as_ptr(), LvalueRef::bind(&v));
    object!(m, (RandomAccessIterator<i32>), |m| {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = (v).begin());
            temporary!(__tmp_4 = (v).end());
            partition_4(
                m,
                ParameterObject::bind(&mut __tmp_3),
                ParameterObject::bind(&mut __tmp_4),
                Some(odd_2 as unsafe fn(i32) -> bool),
            )
        })
    });
    {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((match ((temporary!(__tmp_6 = (v).begin()) as *const RandomAccessIterator<i32>),) {
                (__tmp_5,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut m).bind_lvalue_const(),
                        (__tmp_5).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32),
        )
    };
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_7 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_8 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_9 = (v).begin());
                temporary!(__tmp_10 = (v).end());
                stable_partition_5(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                    Some(odd_2 as unsafe fn(i32) -> bool),
                )
            });
        }
    };
    pr_1(c"sp".as_ptr(), LvalueRef::bind(&v));
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_11 = (v).begin());
            temporary!(__tmp_12 = (v).end());
            make_heap_6(
                ParameterObject::bind(&mut __tmp_11),
                ParameterObject::bind(&mut __tmp_12),
            )
        })
    };
    CxxVector::push_back((&mut v).bind_lvalue(), (42));
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_13 = (v).begin());
            temporary!(__tmp_14 = (v).end());
            push_heap_7(
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
            )
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(v).front()));
    {
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_15 = (v).begin());
            temporary!(__tmp_16 = (v).end());
            pop_heap_8(
                ParameterObject::bind(&mut __tmp_15),
                ParameterObject::bind(&mut __tmp_16),
            )
        })
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*(v).back()));
    CxxVector::pop_back((&mut v).bind_lvalue());
    {
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_17 = (v).begin());
            temporary!(__tmp_18 = (v).end());
            sort_heap_9(
                ParameterObject::bind(&mut __tmp_17),
                ParameterObject::bind(&mut __tmp_18),
            )
        })
    };
    pr_1(c"heap".as_ptr(), LvalueRef::bind(&v));
    object!(a, (CxxVector<i32>), |a| Constructor::construct(
        (a),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 3, 5, 7,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(b, (CxxVector<i32>), |b| Constructor::construct(
        (b),
        (
            (&mut (CxxInitializerList::new((&mut ([3, 4, 5, 6,]) as *const i32), 4)))
                .bind_parameter_object(),
        )
    ));
    object!(o, (CxxVector<i32>), |o| Constructor::construct((o), ()));
    {
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_19 = (a).begin());
            temporary!(__tmp_20 = (a).end());
            temporary!(__tmp_21 = (b).begin());
            temporary!(__tmp_22 = (b).end());
            set_union_10(
                ParameterObject::bind(&mut __tmp_19),
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
                ParameterObject::bind(&mut __tmp_22),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_1(c"un".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_23 = (a).begin());
            temporary!(__tmp_24 = (a).end());
            temporary!(__tmp_25 = (b).begin());
            temporary!(__tmp_26 = (b).end());
            set_intersection_11(
                ParameterObject::bind(&mut __tmp_23),
                ParameterObject::bind(&mut __tmp_24),
                ParameterObject::bind(&mut __tmp_25),
                ParameterObject::bind(&mut __tmp_26),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_1(c"in".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_27 = (a).begin());
            temporary!(__tmp_28 = (a).end());
            temporary!(__tmp_29 = (b).begin());
            temporary!(__tmp_30 = (b).end());
            merge_12(
                ParameterObject::bind(&mut __tmp_27),
                ParameterObject::bind(&mut __tmp_28),
                ParameterObject::bind(&mut __tmp_29),
                ParameterObject::bind(&mut __tmp_30),
                back_inserter_0(LvalueRef::bind(&mut o)),
            )
        })
    };
    pr_1(c"mg".as_ptr(), LvalueRef::bind(&o));
    CxxVector::clear((&mut o).bind_lvalue());
    {
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_31 = (v).begin());
            temporary!(__tmp_32 = (v).end());
            copy_if_13(
                ParameterObject::bind(&mut __tmp_31),
                ParameterObject::bind(&mut __tmp_32),
                back_inserter_0(LvalueRef::bind(&mut o)),
                FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                    unsafe {
                        return ((x) > (5));
                    }
                }),
            )
        })
    };
    pr_1(c"ci".as_ptr(), LvalueRef::bind(&o));
    let mut arr: [i32; 3] = [3, 1, 2];
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            let _first: *mut i32 = arr.as_mut_ptr();
            let _last: *mut i32 = arr.as_mut_ptr().offset((3) as isize);
            next_permutation_14(_first, _last)
        })
    {
        __do_while = false;
        libc::printf(
            c"%d%d%d ".as_ptr() as *const libc::c_char,
            (arr[(0) as usize]),
            (arr[(1) as usize]),
            (arr[(2) as usize]),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(ps, (CxxVector<P>), |ps| {
        temporary!(__tmp_33: [ P ; 3] = ZeroInitialization::zero_init());
        Constructor::construct(
            (ps),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_33 = [
                        P {
                            a: 3,
                            n: std::slice::from_raw_parts(
                                (c"c".as_ptr()),
                                (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                        P {
                            a: 1,
                            n: std::slice::from_raw_parts(
                                (c"a".as_ptr()),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                        P {
                            a: 2,
                            n: std::slice::from_raw_parts(
                                (c"b".as_ptr()),
                                (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec(),
                        },
                    ]
                ) as *const P),
                3,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_34: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_34 = (ps).begin());
            temporary!(__tmp_35 = (ps).end());
            sort_15(
                ParameterObject::bind(&mut __tmp_34),
                ParameterObject::bind(&mut __tmp_35),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(
                    |x: LvalueRef<Const<P>>, y: LvalueRef<Const<P>>| -> bool {
                        unsafe {
                            let x = (x.as_ptr() as *const P);
                            let y = (y.as_ptr() as *const P);
                            return ((*x).n).compare_chars(((*y).n).chars()).is_gt();
                        }
                    },
                ),
            )
        })
    };
    {
        let mut __begin1: RandomAccessIterator<P> = (ps).begin();
        let mut __end1: RandomAccessIterator<P> = (ps).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let p: *mut P = &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut P));
            libc::printf(c"%s".as_ptr() as *const libc::c_char, (((*p).n).as_ptr()));
        }
    }
    object!(it, (RandomAccessIterator<P>), |it| {
        temporary!(__tmp_36: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_36 = (ps).begin());
            temporary!(__tmp_37 = (ps).end());
            find_if_16(
                it,
                ParameterObject::bind(&mut __tmp_36),
                ParameterObject::bind(&mut __tmp_37),
                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(|p: LvalueRef<Const<P>>| -> bool {
                    unsafe {
                        let p = (p.as_ptr() as *const P);
                        return (((*p).a) == (2));
                    }
                }),
            )
        })
    });
    libc::printf(
        c" %s\n".as_ptr() as *const libc::c_char,
        (((*Indirection::indirection((&mut it).bind_lvalue_const()).as_ptr()).n).as_ptr()),
    );
    {
        temporary!(__tmp_38: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_40: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_38 = (ps).begin());
            temporary!(
                __tmp_39,
                Addition::addition(
                    (&raw mut __tmp_39),
                    (&mut ((ps).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_40 = (ps).end());
            partial_sort_17(
                ParameterObject::bind(&mut __tmp_38),
                ParameterObject::bind(&mut __tmp_39),
                ParameterObject::bind(&mut __tmp_40),
            )
        })
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (((*(ps).element((0_usize))).n).as_ptr()),
    );
    {
        temporary!(__tmp_43: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut ps).bind_lvalue(),
            (temporary!(
                __tmp_41,
                Constructor::construct(
                    (&raw mut __tmp_41),
                    ((temporary!(
                        __tmp_42,
                        ({
                            temporary!(__tmp_43 = (ps).begin());
                            temporary!(__tmp_44 = (ps).end());
                            remove_if_18(
                                &raw mut __tmp_42,
                                ParameterObject::bind(&mut __tmp_43),
                                ParameterObject::bind(&mut __tmp_44),
                                FnPtr::<fn(LvalueRef<Const<P>>) -> bool>::new(
                                    |p: LvalueRef<Const<P>>| -> bool {
                                        unsafe {
                                            let p = (p.as_ptr() as *const P);
                                            return (((*p).a) == (1));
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
                __tmp_45,
                Constructor::construct(
                    (&raw mut __tmp_45),
                    ((&mut ((ps).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    libc::printf(c"%zu\n".as_ptr() as *const libc::c_char, ((ps).size()));
    let mut s: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"hello".as_ptr()),
        (0..)
            .take_while(|&i| *(c"hello".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_46: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_46 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_47 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            reverse_19(
                ParameterObject::bind(&mut __tmp_46),
                ParameterObject::bind(&mut __tmp_47),
            )
        })
    };
    {
        temporary!(__tmp_48: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_51: libc::c_char = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_48 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_49 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            temporary!(__tmp_50 = ('l' as libc::c_char));
            temporary!(__tmp_51 = ('L' as libc::c_char));
            replace_20(
                ParameterObject::bind(&mut __tmp_48),
                ParameterObject::bind(&mut __tmp_49),
                LvalueRef::bind(&mut __tmp_50),
                LvalueRef::bind(&mut __tmp_51),
            )
        })
    };
    {
        temporary!(__tmp_52: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: libc::c_char = ZeroInitialization::zero_init());
        libc::printf(
            c"%s %d\n".as_ptr() as *const libc::c_char,
            ((s).as_ptr()),
            (({
                temporary!(__tmp_52 = RandomAccessIterator::Vec((s).as_mut_ptr()));
                temporary!(
                    __tmp_53 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1))
                );
                temporary!(__tmp_54 = ('L' as libc::c_char));
                count_21(
                    ParameterObject::bind(&mut __tmp_52),
                    ParameterObject::bind(&mut __tmp_53),
                    LvalueRef::bind(&mut __tmp_54),
                )
            }) as i32),
        )
    };
    object!(j, (Vec<libc::c_char>), |j| {
        temporary!(__tmp_55: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_55 = (ps).begin());
            temporary!(__tmp_56 = (ps).end());
            temporary!(
                __tmp_57 = std::slice::from_raw_parts(
                    (c"x".as_ptr()),
                    (0..).take_while(|&i| *(c"x".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            accumulate_22(
                j,
                ParameterObject::bind(&mut __tmp_55),
                ParameterObject::bind(&mut __tmp_56),
                ParameterObject::bind(&mut __tmp_57),
                FnPtr::<
                    fn(
                        *mut Vec<libc::c_char>,
                        ParameterObject<Vec<libc::c_char>>,
                        LvalueRef<Const<P>>,
                    ),
                >::new(
                    |__return: *mut Vec<libc::c_char>,
                     acc: ParameterObject<Vec<libc::c_char>>,
                     p: LvalueRef<Const<P>>| {
                        unsafe {
                            let acc = (acc.as_ptr() as *mut Vec<libc::c_char>);
                            let p = (p.as_ptr() as *const P);
                            __return.write({
                                let mut __s = ((*acc).clone());
                                __s.append_chars(((*p).n).chars());
                                __s
                            });
                            return;
                        }
                    },
                ),
            )
        })
    });
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, ((j).as_ptr()));
    {
        temporary!(__tmp_59: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_58: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_60: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_63: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_64: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(
                    __tmp_58 = CxxInitializerList::new(
                        (temporary!(__tmp_59 = [4, 2, 8,]) as *const i32),
                        3
                    )
                );
                min_23(ParameterObject::bind(&mut __tmp_58))
            }),
            ({
                temporary!(
                    __tmp_60 = CxxInitializerList::new(
                        (temporary!(__tmp_61 = [4, 2, 8,]) as *const i32),
                        3
                    )
                );
                max_24(ParameterObject::bind(&mut __tmp_60))
            }),
            (*(({
                temporary!(__tmp_62 = 15);
                temporary!(__tmp_63 = 0);
                temporary!(__tmp_64 = 10);
                clamp_25(
                    LvalueRef::bind(&mut __tmp_62),
                    LvalueRef::bind(&mut __tmp_63),
                    LvalueRef::bind(&mut __tmp_64),
                )
            })
            .as_ptr() as *const i32)),
        )
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (gcd_26(12, 18)),
        (lcm_27(4, 6)),
    );
    object!(
        mm,
        ((RandomAccessIterator<i32>, RandomAccessIterator<i32>)),
        |mm| {
            temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_65 = (a).begin());
                temporary!(__tmp_66 = (a).end());
                minmax_element_28(
                    mm,
                    ParameterObject::bind(&mut __tmp_65),
                    ParameterObject::bind(&mut __tmp_66),
                )
            })
        }
    );
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((Indirection::indirection((&mut (mm).0).bind_lvalue_const())).as_ptr() as *mut i32)),
        (*((Indirection::indirection((&mut (mm).1).bind_lvalue_const())).as_ptr() as *mut i32)),
    );
    {
        temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_73: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_75: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_67 = (a).begin());
                temporary!(__tmp_68 = (a).end());
                temporary!(__tmp_69 = (b).begin());
                inner_product_29(
                    ParameterObject::bind(&mut __tmp_67),
                    ParameterObject::bind(&mut __tmp_68),
                    ParameterObject::bind(&mut __tmp_69),
                    0,
                )
            }),
            (({
                temporary!(__tmp_70 = (a).begin());
                temporary!(__tmp_71 = (a).end());
                temporary!(__tmp_72 = (b).begin());
                equal_30(
                    ParameterObject::bind(&mut __tmp_70),
                    ParameterObject::bind(&mut __tmp_71),
                    ParameterObject::bind(&mut __tmp_72),
                )
            }) as i32),
            (({
                temporary!(__tmp_73 = (a).begin());
                temporary!(__tmp_74 = (a).end());
                temporary!(__tmp_75 = 5);
                binary_search_31(
                    ParameterObject::bind(&mut __tmp_73),
                    ParameterObject::bind(&mut __tmp_74),
                    LvalueRef::bind(&mut __tmp_75),
                )
            }) as i32),
        )
    };
    object!(
        er,
        ((RandomAccessIterator<i32>, RandomAccessIterator<i32>)),
        |er| {
            temporary!(__tmp_76: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_78: i32 = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_76 = (o).begin());
                temporary!(__tmp_77 = (o).end());
                temporary!(__tmp_78 = 7);
                equal_range_32(
                    er,
                    ParameterObject::bind(&mut __tmp_76),
                    ParameterObject::bind(&mut __tmp_77),
                    LvalueRef::bind(&mut __tmp_78),
                )
            })
        }
    );
    {
        temporary!(__tmp_79: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(
                    __tmp_79,
                    Constructor::construct(
                        (&raw mut __tmp_79),
                        ((&mut (er).0).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_80,
                    Constructor::construct(
                        (&raw mut __tmp_80),
                        ((&mut (er).1).bind_lvalue_const(),)
                    )
                );
                distance_33(
                    ParameterObject::bind(&mut __tmp_79),
                    ParameterObject::bind(&mut __tmp_80),
                )
            }) as i32),
        )
    };
    let mut mp: Map<i32, (i32, i32)> = Map::new();
    let _dtor_mp = DestroyGuard::new(&raw mut mp);
    (*(mp).subscript_move((&mut (1)), || 0_i32)) = 2;
    (*(mp).subscript_move((&mut (5)), || 0_i32)) = 6;
    object!(mi, (BidirectionalIterator<(i32, i32)>), |mi| {
        temporary!(__tmp_81: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_82: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_81 = (mp).begin());
            temporary!(__tmp_82 = (mp).end());
            find_if_34(
                mi,
                ParameterObject::bind(&mut __tmp_81),
                ParameterObject::bind(&mut __tmp_82),
                FnPtr::<fn(LvalueRef<Const<(i32, i32)>>) -> bool>::new(
                    |p: LvalueRef<Const<(i32, i32)>>| -> bool {
                        unsafe {
                            let p = (p.as_ptr() as *const (i32, i32));
                            return (((*p).1) == (6));
                        }
                    },
                ),
            )
        })
    });
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        ((*Indirection::indirection((&mut mi).bind_lvalue_const()).as_ptr()).0),
    );
    {
        temporary!(__tmp_84: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        temporary!(__tmp_83: BidirectionalIterator<(i32, i32)> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ((*Indirection::indirection(
                (temporary!(
                    __tmp_83,
                    ({
                        temporary!(__tmp_84 = (mp).begin());
                        next_35(
                            &raw mut __tmp_83,
                            ParameterObject::bind(&mut __tmp_84),
                            1_isize,
                        )
                    })
                ))
                .bind_lvalue_const(),
            )
            .as_ptr())
            .1),
        )
    };
    object!(f, (CxxVector<i32>), |f| Constructor::construct(
        (f),
        ((4_usize),)
    ));
    {
        temporary!(__tmp_85: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_86: i32 = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_85 = (f).begin());
                temporary!(__tmp_86 = 9);
                fill_n_36(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_85),
                    2,
                    LvalueRef::bind(&mut __tmp_86),
                )
            });
        }
    };
    let mut g: i32 = 0;
    {
        temporary!(__tmp_87: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_88: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_87,
                Addition::addition(
                    (&raw mut __tmp_87),
                    (&mut ((f).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_88 = (f).end());
            generate_37(
                ParameterObject::bind(&mut __tmp_87),
                ParameterObject::bind(&mut __tmp_88),
                lambda!(
                    {
                        let g: *mut i32 = &mut g;
                    },
                    || -> i32 {
                        return (*(*g).prefix_inc());
                    }
                ),
            )
        })
    };
    pr_1(c"fg".as_ptr(), LvalueRef::bind(&f));
    {
        temporary!(__tmp_89: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_90: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_89 = (f).begin());
                temporary!(__tmp_90 = (f).end());
                temporary!(__tmp_91 = (f).begin());
                partial_sum_38(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_89),
                    ParameterObject::bind(&mut __tmp_90),
                    ParameterObject::bind(&mut __tmp_91),
                )
            });
        }
    };
    pr_1(c"ps".as_ptr(), LvalueRef::bind(&f));
    {
        temporary!(__tmp_92: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_92 = (f).begin());
                temporary!(__tmp_93 = (f).end());
                is_sorted_39(
                    ParameterObject::bind(&mut __tmp_92),
                    ParameterObject::bind(&mut __tmp_93),
                )
            }) as i32),
        )
    };
    {
        temporary!(__tmp_94: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_95: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_94 = (v).begin());
            temporary!(
                __tmp_95,
                Addition::addition(
                    (&raw mut __tmp_95),
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_96 = (v).end());
            nth_element_40(
                ParameterObject::bind(&mut __tmp_94),
                ParameterObject::bind(&mut __tmp_95),
                ParameterObject::bind(&mut __tmp_96),
            )
        })
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(v).element((2_usize))),
    );
    {
        temporary!(__tmp_97: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_99: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_97 = (a).begin());
                temporary!(__tmp_98 = (a).end());
                temporary!(__tmp_99 = (b).begin());
                swap_ranges_41(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_97),
                    ParameterObject::bind(&mut __tmp_98),
                    ParameterObject::bind(&mut __tmp_99),
                )
            });
        }
    };
    pr_1(c"sr".as_ptr(), LvalueRef::bind(&a));
    {
        temporary!(__tmp_100: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_102: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_103: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            (({
                temporary!(__tmp_100 = (a).begin());
                temporary!(__tmp_101 = (a).end());
                temporary!(__tmp_102 = (b).begin());
                temporary!(__tmp_103 = (b).end());
                lexicographical_compare_42(
                    ParameterObject::bind(&mut __tmp_100),
                    ParameterObject::bind(&mut __tmp_101),
                    ParameterObject::bind(&mut __tmp_102),
                    ParameterObject::bind(&mut __tmp_103),
                )
            }) as i32),
        )
    };
    return 0;
}
pub unsafe fn advance_by_43(
    it: LvalueRef<BidirectionalIterator<(i32, i32)>>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = (it.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    'loop_: while ((n) > (0_i64)) {
        'for_body: {
            PrefixIncrement::prefix_increment((it).bind_lvalue()).as_ptr();
        }
        n.prefix_dec();
    }
    'loop_: while ((n) < (0_i64)) {
        'for_body: {
            PrefixDecrement::prefix_decrement((it).bind_lvalue()).as_ptr();
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_by_44(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<i32>);
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_45(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = (it.as_ptr() as *mut RandomAccessIterator<i32>);
    advance_by_44(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_46(it: LvalueRef<BidirectionalIterator<(i32, i32)>>, mut n: i64) {
    let it = (it.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    advance_by_43(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_47(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_33(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_104: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_105: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_104,
                Constructor::construct((&raw mut __tmp_104), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_105,
                Constructor::construct((&raw mut __tmp_105), ((last).bind_lvalue_const(),))
            );
            distance_between_47(
                ParameterObject::bind(&mut __tmp_104),
                ParameterObject::bind(&mut __tmp_105),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub unsafe fn next_35(
    __return: *mut BidirectionalIterator<(i32, i32)>,
    it: ParameterObject<BidirectionalIterator<(i32, i32)>>,
    mut n: isize,
) {
    let it = (it.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    advance_46(LvalueRef::bind(it), (n as i64));
    Constructor::construct((__return), ((it).bind_rvalue(),));
    return;
}
pub unsafe fn find_if_16(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn find_if_34(
    __return: *mut BidirectionalIterator<(i32, i32)>,
    first: ParameterObject<BidirectionalIterator<(i32, i32)>>,
    last: ParameterObject<BidirectionalIterator<(i32, i32)>>,
    mut pred: FnPtr<fn(LvalueRef<Const<(i32, i32)>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    let last = (last.as_ptr() as *mut BidirectionalIterator<(i32, i32)>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut (i32, i32))),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn count_21(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    value: LvalueRef<Const<libc::c_char>>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let value = (value.as_ptr() as *const libc::c_char);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)) as i32)
                == ((*value) as i32))
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn equal_30(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
                == (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return true;
}
pub unsafe fn copy_if_13(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut out),
                );
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn swap_ranges_41(
    __return: *mut RandomAccessIterator<i32>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            swap(
                ((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32)
                    .bind_lvalue(),
                ((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32)
                    .bind_lvalue(),
            );
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first2).bind_rvalue(),));
    return;
}
pub unsafe fn replace_20(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    old_value: LvalueRef<Const<libc::c_char>>,
    new_value: LvalueRef<Const<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let old_value = (old_value.as_ptr() as *const libc::c_char);
    let new_value = (new_value.as_ptr() as *const libc::c_char);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (((*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                as *mut libc::c_char)) as i32)
                == ((*old_value) as i32))
            {
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut libc::c_char)) = (*new_value);
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn fill_n_36(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut n: i32,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                    (*value);
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
            i.prefix_inc();
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn generate_37(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut gen_: FnPtr<fn() -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                (gen_.call()).clone();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn remove_if_18(
    __return: *mut RandomAccessIterator<P>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        out,
        (RandomAccessIterator<P>),
        |out| Constructor::construct((out), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut P)),
            ))) {
                ({
                    let _arg0: *mut P =
                        &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P));
                    assign!(
                        (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                            as *mut P)) = RvalueRef(*_arg0)
                    )
                });
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn reverse_48(mut first: *mut i32, mut last: *mut i32) {
    'loop_: while ((first) != (last)) {
        last.prefix_dec();
        if ((first) == (last)) {
            return;
        }
        swap((first).bind_lvalue(), (last).bind_lvalue());
        first.prefix_inc();
    }
}
pub unsafe fn reverse_19(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        swap(
            ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
                .bind_lvalue(),
            ((Indirection::indirection((last).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
                .bind_lvalue(),
        );
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn rotate_3(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(write, (RandomAccessIterator<i32>), |write| {
        Constructor::construct((write), ((first).bind_lvalue_const(),))
    });
    object!(next_read, (RandomAccessIterator<i32>), |next_read| {
        Constructor::construct((next_read), ((first).bind_lvalue_const(),))
    });
    {
        object!(read, (RandomAccessIterator<i32>), |read| {
            Constructor::construct((read), ((middle).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut read).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (&mut write).bind_lvalue_const(),
                    (&mut next_read).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (&mut next_read).bind_lvalue(),
                        (&mut read).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                swap(
                    ((Indirection::indirection((&mut write).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                    ((Indirection::indirection((&mut read).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_106: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_107: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_108: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(
                    __tmp_106,
                    Constructor::construct(
                        (&raw mut __tmp_106),
                        ((&mut write).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_107,
                    Constructor::construct(
                        (&raw mut __tmp_107),
                        ((&mut next_read).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_108,
                    Constructor::construct((&raw mut __tmp_108), ((last).bind_lvalue_const(),))
                );
                rotate_3(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_106),
                    ParameterObject::bind(&mut __tmp_107),
                    ParameterObject::bind(&mut __tmp_108),
                )
            });
        }
    };
    Constructor::construct((__return), ((&mut write).bind_rvalue(),));
    return;
}
pub unsafe fn partition_4(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: Option<unsafe fn(i32) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && ((pred).unwrap()(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
    )) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (pred).unwrap()(
                (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                swap(
                    ((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)
                        .bind_lvalue(),
                    ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                        as *mut i32)
                        .bind_lvalue(),
                );
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn stable_partition_5(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: Option<unsafe fn(i32) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && ((pred).unwrap()(
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
    )) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((first).bind_rvalue(),));
        return;
    }
    object!(
        it,
        (RandomAccessIterator<i32>),
        |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (pred).unwrap()(
                (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                object!(next, (RandomAccessIterator<i32>), |next| {
                    Constructor::construct((next), ((&mut it).bind_lvalue_const(),))
                });
                PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
                {
                    temporary!(__tmp_109: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_110: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_111: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                        ({
                            temporary!(
                                __tmp_109,
                                Constructor::construct(
                                    (&raw mut __tmp_109),
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_110,
                                Constructor::construct(
                                    (&raw mut __tmp_110),
                                    ((&mut it).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_111,
                                Constructor::construct(
                                    (&raw mut __tmp_111),
                                    ((&mut next).bind_lvalue_const(),)
                                )
                            );
                            rotate_3(
                                &raw mut __v,
                                ParameterObject::bind(&mut __tmp_109),
                                ParameterObject::bind(&mut __tmp_110),
                                ParameterObject::bind(&mut __tmp_111),
                            )
                        });
                    }
                };
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_until_49(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((last).bind_rvalue(),));
        return;
    }
    object!(next, (RandomAccessIterator<i32>), |next| {
        Constructor::construct((next), ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)))
            {
                Constructor::construct((__return), ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_39(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    return {
        temporary!(__tmp_113: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_114: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_112: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(
                __tmp_112,
                ({
                    temporary!(
                        __tmp_113,
                        Constructor::construct(
                            (&raw mut __tmp_113),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_114,
                        Constructor::construct((&raw mut __tmp_114), ((last).bind_lvalue_const(),))
                    );
                    is_sorted_until_49(
                        &raw mut __tmp_112,
                        ParameterObject::bind(&mut __tmp_113),
                        ParameterObject::bind(&mut __tmp_114),
                    )
                })
            ))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn lower_bound_50(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    let mut n: isize = {
        temporary!(__tmp_115: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_116: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_115,
                Constructor::construct((&raw mut __tmp_115), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_116,
                Constructor::construct((&raw mut __tmp_116), ((last).bind_lvalue_const(),))
            );
            distance_33(
                ParameterObject::bind(&mut __tmp_115),
                ParameterObject::bind(&mut __tmp_116),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_45(LvalueRef::bind(&mut middle), (half as i64));
        if ((*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr() as *mut i32))
            < (*value))
        {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        } else {
            n = half;
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn upper_bound_51(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    let mut n: isize = {
        temporary!(__tmp_117: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_118: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_117,
                Constructor::construct((&raw mut __tmp_117), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_118,
                Constructor::construct((&raw mut __tmp_118), ((last).bind_lvalue_const(),))
            );
            distance_33(
                ParameterObject::bind(&mut __tmp_117),
                ParameterObject::bind(&mut __tmp_118),
            )
        })
    };
    'loop_: while ((n) > (0_isize)) {
        let mut half: isize = ((n) / (2_isize));
        object!(middle, (RandomAccessIterator<i32>), |middle| {
            Constructor::construct((middle), ((first).bind_lvalue_const(),))
        });
        advance_45(LvalueRef::bind(&mut middle), (half as i64));
        if ((*value)
            < (*((Indirection::indirection((&mut middle).bind_lvalue_const())).as_ptr()
                as *mut i32)))
        {
            n = half;
        } else {
            PrefixIncrement::prefix_increment((&mut middle).bind_lvalue()).as_ptr();
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut middle).bind_lvalue_const())
                .as_ptr();
            n -= ((half) + (1_isize));
        }
    }
    Constructor::construct((__return), ((first).bind_rvalue(),));
    return;
}
pub unsafe fn equal_range_32(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    __return.write({
        temporary!(__tmp_119: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_120: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_121: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_122: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        (
            ({
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_119,
                        Constructor::construct(
                            (&raw mut __tmp_119),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_120,
                        Constructor::construct((&raw mut __tmp_120), ((last).bind_lvalue_const(),))
                    );
                    lower_bound_50(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_119),
                        ParameterObject::bind(&mut __tmp_120),
                        LvalueRef::bind(value),
                    )
                });
                __v
            }),
            ({
                let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
                ({
                    temporary!(
                        __tmp_121,
                        Constructor::construct(
                            (&raw mut __tmp_121),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_122,
                        Constructor::construct((&raw mut __tmp_122), ((last).bind_lvalue_const(),))
                    );
                    upper_bound_51(
                        &raw mut __v,
                        ParameterObject::bind(&mut __tmp_121),
                        ParameterObject::bind(&mut __tmp_122),
                        LvalueRef::bind(value),
                    )
                });
                __v
            }),
        )
    });
    return;
}
pub unsafe fn binary_search_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    value: LvalueRef<Const<i32>>,
) -> bool {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let value = (value.as_ptr() as *const i32);
    object!(it, (RandomAccessIterator<i32>), |it| {
        temporary!(__tmp_123: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_124: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_123,
                Constructor::construct((&raw mut __tmp_123), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_124,
                Constructor::construct((&raw mut __tmp_124), ((last).bind_lvalue_const(),))
            );
            lower_bound_50(
                it,
                ParameterObject::bind(&mut __tmp_123),
                ParameterObject::bind(&mut __tmp_124),
                LvalueRef::bind(value),
            )
        })
    });
    return (NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!((*value)
        < (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut i32))));
}
pub unsafe fn merge_12(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            (first1).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        )) && ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(&raw mut out),
        );
    }
    return out;
}
pub unsafe fn set_union_10(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) || (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if (Cpp17EqualityComparable::is_equal(
            (first1).bind_lvalue_const(),
            (last1).bind_lvalue_const(),
        )) || ((NotEqualComparable::is_not_equal(
            (first2).bind_lvalue_const(),
            (last2).bind_lvalue_const(),
        )) && ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))))
        {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first2 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            if (NotEqualComparable::is_not_equal(
                (first2).bind_lvalue_const(),
                (last2).bind_lvalue_const(),
            )) && (!((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32))))
            {
                PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
            }
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        }
        std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
            LvalueRef::bind(&raw mut out),
        );
    }
    return out;
}
pub unsafe fn set_intersection_11(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32))
            < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32)))
        {
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        } else if ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
            as *mut i32))
            < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32)))
        {
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
    }
    return out;
}
pub unsafe fn push_heap_7(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr()))
        {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn sift_down_52(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ((*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
                < (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr()))
        {
            child.prefix_inc();
        }
        if !((*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr())
            < (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr()))
        {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn sift_down_53(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut parent: i64,
    mut n: i64,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _o: *const P = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                P::operator_lt(
                    LvalueRef::bind(
                        &raw const (*Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(child as isize)).bind_lvalue_const(),
                        )
                        .as_ptr()),
                    ),
                    LvalueRef::bind(_o),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _o: *const P = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            P::operator_lt(
                LvalueRef::bind(
                    &raw const (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(parent as isize)).bind_lvalue_const(),
                    )
                    .as_ptr()),
                ),
                LvalueRef::bind(_o),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_125: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_125,
                    Constructor::construct((&raw mut __tmp_125), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_52(ParameterObject::bind(&mut __tmp_125), _parent, _n)
            })
        };
    }
}
pub unsafe fn pop_heap_54(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_126: RandomAccessIterator<P> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_126,
                    Constructor::construct((&raw mut __tmp_126), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_53(ParameterObject::bind(&mut __tmp_126), _parent, _n)
            })
        };
    }
}
pub unsafe fn make_heap_6(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_127: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_127,
                        Constructor::construct(
                            (&raw mut __tmp_127),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_52(
                        ParameterObject::bind(&mut __tmp_127),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn make_heap_55(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    {
        let mut i: isize = ((n) / (2_isize));
        'loop_: while ((i) > (0_isize)) {
            i.prefix_dec();
            {
                temporary!(__tmp_128: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_128,
                        Constructor::construct(
                            (&raw mut __tmp_128),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    sift_down_53(
                        ParameterObject::bind(&mut __tmp_128),
                        (i as i64),
                        (n as i64),
                    )
                })
            };
        }
    }
}
pub unsafe fn sort_heap_9(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_129: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_130: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_129,
                        Constructor::construct(
                            (&raw mut __tmp_129),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_130,
                        Constructor::construct((&raw mut __tmp_130), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_8(
                        ParameterObject::bind(&mut __tmp_129),
                        ParameterObject::bind(&mut __tmp_130),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_heap_56(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    'loop_: while (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize))
    {
        'for_body: {
            {
                temporary!(__tmp_131: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                temporary!(__tmp_132: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_131,
                        Constructor::construct(
                            (&raw mut __tmp_131),
                            ((first).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_132,
                        Constructor::construct((&raw mut __tmp_132), ((last).bind_lvalue_const(),))
                    );
                    pop_heap_54(
                        ParameterObject::bind(&mut __tmp_131),
                        ParameterObject::bind(&mut __tmp_132),
                    )
                })
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn sort_15(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    {
        temporary!(__tmp_133: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_134: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_133,
                Constructor::construct((&raw mut __tmp_133), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_134,
                Constructor::construct((&raw mut __tmp_134), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (&mut (comp.copy_from())).bind_parameter_object(),
        )
    };
}
pub unsafe fn partial_sort_17(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let middle = (middle.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    {
        temporary!(__tmp_135: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_136: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_135,
                Constructor::construct((&raw mut __tmp_135), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_136,
                Constructor::construct((&raw mut __tmp_136), ((middle).bind_lvalue_const(),))
            );
            make_heap_55(
                ParameterObject::bind(&mut __tmp_135),
                ParameterObject::bind(&mut __tmp_136),
            )
        })
    };
    {
        object!(it, (RandomAccessIterator<P>), |it| Constructor::construct(
            (it),
            ((middle).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _o: *const P = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut P));
                    P::operator_lt(
                        LvalueRef::bind(
                            &raw const (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                .as_ptr() as *mut P)),
                        ),
                        LvalueRef::bind(_o),
                    )
                }) {
                    swap(
                        ((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut P)
                            .bind_lvalue(),
                        ((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                            as *mut P)
                            .bind_lvalue(),
                    );
                    {
                        temporary!(__tmp_137: RandomAccessIterator<P> = ZeroInitialization::zero_init());
                        ({
                            temporary!(
                                __tmp_137,
                                Constructor::construct(
                                    (&raw mut __tmp_137),
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            let _parent: i64 = (({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (middle).bind_lvalue_const(),
                                );
                                __r
                            }) as i64);
                            let _n: i64 = (({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (first).bind_lvalue_const(),
                                );
                                __r
                            }) as i64);
                            sift_down_53(ParameterObject::bind(&mut __tmp_137), _parent, _n)
                        })
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_138: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        temporary!(__tmp_139: RandomAccessIterator<P> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_138,
                Constructor::construct((&raw mut __tmp_138), ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_139,
                Constructor::construct((&raw mut __tmp_139), ((middle).bind_lvalue_const(),))
            );
            sort_heap_56(
                ParameterObject::bind(&mut __tmp_138),
                ParameterObject::bind(&mut __tmp_139),
            )
        })
    };
}
pub unsafe fn nth_element_40(
    first: ParameterObject<RandomAccessIterator<i32>>,
    nth: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let nth = (nth.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_140: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_141: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_140,
                Constructor::construct((&raw mut __tmp_140), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_141,
                Constructor::construct((&raw mut __tmp_141), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
}
pub unsafe fn min_23(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*it) < (*result)) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return (*result);
}
pub unsafe fn max_24(list: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let list = (list.as_ptr() as *mut CxxInitializerList<i32>);
    let mut result: *const i32 = (*list).begin();
    {
        let mut it: *const i32 = (*list).begin();
        'loop_: while ((it) != ((*list).end())) {
            'for_body: {
                if ((*result) < (*it)) {
                    result = it;
                }
            }
            it.prefix_inc();
        }
    }
    return (*result);
}
pub unsafe fn clamp_25(
    value: LvalueRef<Const<i32>>,
    low: LvalueRef<Const<i32>>,
    high: LvalueRef<Const<i32>>,
) -> LvalueRef<Const<i32>> {
    let value = (value.as_ptr() as *const i32);
    let low = (low.as_ptr() as *const i32);
    let high = (high.as_ptr() as *const i32);
    return LvalueRef::bind(if ((*value) < (*low)) {
        (low)
    } else {
        (if ((*high) < (*value)) {
            (high)
        } else {
            (value)
        })
    });
}
pub unsafe fn minmax_element_28(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    object!(low, (RandomAccessIterator<i32>), |low| {
        Constructor::construct((low), ((first).bind_lvalue_const(),))
    });
    object!(high, (RandomAccessIterator<i32>), |high| {
        Constructor::construct((high), ((first).bind_lvalue_const(),))
    });
    {
        object!(
            it,
            (RandomAccessIterator<i32>),
            |it| Constructor::construct((it), ((first).bind_lvalue_const(),))
        );
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if ((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !((*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    < (*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                        as *mut i32)))
                {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut it).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    __return.write((((low).clone()), ((high).clone())));
    return;
}
pub unsafe fn lexicographical_compare_42(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    let last2 = (last2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    ) {
        'for_body: {
            if (Cpp17EqualityComparable::is_equal(
                (first1).bind_lvalue_const(),
                (last1).bind_lvalue_const(),
            )) || ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut i32))
                < (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return true;
            }
            if ((*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut i32)))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn next_permutation_14(mut first: *mut i32, mut last: *mut i32) -> bool {
    if ((first) == (last)) {
        return false;
    }
    let mut i: *mut i32 = last;
    i.prefix_dec();
    'loop_: while ((i) != (first)) {
        let mut next: *mut i32 = i;
        i.prefix_dec();
        if ((*i) < (*next)) {
            let mut j: *mut i32 = last;
            j.prefix_dec();
            'loop_: while !((*i) < (*j)) {
                j.prefix_dec();
            }
            swap((i).bind_lvalue(), (j).bind_lvalue());
            reverse_48(next, last);
            return true;
        }
    }
    reverse_48(first, last);
    return false;
}
pub unsafe fn accumulate_22(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    init: ParameterObject<Vec<libc::c_char>>,
    mut op: FnPtr<
        fn(*mut Vec<libc::c_char>, ParameterObject<Vec<libc::c_char>>, LvalueRef<Const<P>>),
    >,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<P>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<P>);
    let init = (init.as_ptr() as *mut Vec<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_143: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_142: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    (*init) = std::mem::replace(
                        (&mut (*(temporary!(
                            __tmp_142,
                            ({
                                temporary!(__tmp_143 = std::mem::replace((&mut (*init)), vec![0]));
                                op.call(
                                    &raw mut __tmp_142,
                                    ParameterObject::bind(&mut __tmp_143),
                                    LvalueRef::bind(
                                        &(*((Indirection::indirection((first).bind_lvalue_const()))
                                            .as_ptr()
                                            as *mut P)),
                                    ),
                                )
                            })
                        )))),
                        vec![0],
                    );
                }
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace((&mut (*init)), vec![0]));
    return;
}
pub unsafe fn inner_product_29(
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<i32>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<i32>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            init = ((init)
                + ((*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                    as *mut i32))
                    * (*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                        as *mut i32))));
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn partial_sum_38(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct((__return), ((out).bind_rvalue(),));
        return;
    }
    let mut sum: i32 =
        (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
    (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
    PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = sum;
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn gcd_26(mut m: i32, mut n: i32) -> i32 {
    let mut a: i32 = if ((m) < (0)) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if ((n) < (0)) { -(n as i32) } else { (n as i32) };
    'loop_: while ((b) != (0)) {
        let mut rest: i32 = ((a) % (b));
        a = b;
        b = rest;
    }
    return a;
}
pub unsafe fn lcm_27(mut m: i32, mut n: i32) -> i32 {
    if ((m) == (0)) || ((n) == (0)) {
        return 0;
    }
    let mut a: i32 = if ((m) < (0)) { -(m as i32) } else { (m as i32) };
    let mut b: i32 = if ((n) < (0)) { -(n as i32) } else { (n as i32) };
    return (((a) / (gcd_26(a, b))) * (b));
}
impl Constructor<(RvalueRef<Self>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        P::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for P {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
