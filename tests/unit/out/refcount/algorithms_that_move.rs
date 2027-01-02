extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __random_below_0(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut product: u128 = ((({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u64) as u128)
        .wrapping_mul(range as u128);
    let mut low: u64 = product as u64;
    if low < range {
        let mut threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while low < threshold {
            product = ((({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u64) as u128)
                .wrapping_mul(range as u128);
            low = product as u64;
        }
    }
    return (product >> (64 as i32)) as u64;
}
pub fn __random_below_1(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u32,
) -> u32 {
    let g = g.as_pointer();
    let mut product: u64 = ((({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u32) as u64)
        .wrapping_mul(range as u64);
    let mut low: u32 = product as u32;
    if low < range {
        let mut threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while low < threshold {
            product = ((({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u32) as u64)
                .wrapping_mul(range as u64);
            low = product as u32;
        }
    }
    return (product >> (32 as i32)) as u32;
}
pub fn __random_up_to_2(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated: u64 =
        ((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }) as u64)
            as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 = (({
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind((g).clone()),
            )
        }) as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
        'loop_: while result >= end {
            result = (({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u64)
                .wrapping_sub(
                    (({
                        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min()
                    }) as u64) as u64,
                );
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_2(LvalueRef::bind((g).clone()), (range).wrapping_div(n))
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) } ) as u64 ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u64)
        .wrapping_sub(
            (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as u64) as u64,
        );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    #[offset(0)]
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    pub fn min() -> u64 {
        return if 0_u64 == 0_u64 { 1 } else { 0 } as u64;
    }
    pub fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, x_).write(0_u64);
        {
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_pointer();
        let __rhs = if (({
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(0_u64)
        }) == 0_u64)
            && (({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value)
            }) == 0_u64)
        {
            1_u64
        } else {
            { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value) }
        };
        field!(this, x_).write(__rhs);
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        {
            field!(this, x_).write(
                (((((48271_u64 as u128) as u128).wrapping_mul(field!(this, x_).read() as u128))
                    .wrapping_add(0_u64 as u128))
                .wrapping_rem(
                    (if 2147483647_u64 == 0_u64 {
                        1_u64
                    } else {
                        2147483647_u64
                    }) as u128,
                )) as u64,
            );
        }
        return field!(this, x_).read();
    }
    fn __mod(mut value: u64) -> u64 {
        return if 2147483647_u64 == 0_u64 {
            value
        } else {
            (value).wrapping_rem(
                (if 2147483647_u64 == 0_u64 {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
pub fn operator_eq_8(a: LvalueRef<Const<M>>, b: LvalueRef<Const<M>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, v).read() } == { field!(b, v).read() };
}
pub fn operator_lt_9(a: LvalueRef<Const<M>>, b: LvalueRef<Const<M>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, v).read() } < { field!(b, v).read() };
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    pub v: i32,
}
impl M {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
        (*live_7.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<M>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        (*live_7.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl MoveAssignable for M {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<M>) -> LvalueRef<M> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for M {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_7.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
thread_local!(
    pub static live_7: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<M>, |v| CxxVector::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while i < 50 {
            'for_body: {
                CxxVector::emplace_back(
                    &mut v,
                    (<RvalueRef<i32>>::bind(
                        (Rc::new(RefCell::new(i / 3))).as_pointer(),
                    ),),
                );
            }
            i.prefix_inc();
        }
    }
    object!(e, RandomAccessIterator<M>, |e| {
        temporary!(__tmp_0: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it =
                (temporary!(__tmp_0 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last =
                (temporary!(__tmp_1 = Rc::new(RefCell::new((v).end())))).bind_parameter_object();
            if Cpp17EqualityComparable::is_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                Constructor::construct(e.clone(), (__last.as_pointer().bind_rvalue(),));
            } else {
                object!(__write, RandomAccessIterator<M>, |__this| {
                    Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
                });
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ) {
                        PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                        MoveAssignable::move_assign(
                            Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const())
                                .as_pointer()
                                .bind_rvalue(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                Constructor::construct(e.clone(), (__write.as_pointer().bind_rvalue(),));
            }
        }
    });
    {
        temporary!(__tmp_3: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            (match (temporary!(__tmp_3 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_2,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (e.as_pointer()).bind_lvalue_const(),
                            ((__tmp_2).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (e.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_4, {
                temporary!(__tmp_5 = Rc::new(RefCell::new((v).begin())));
                temporary!(
                    __tmp_6,
                    Constructor::construct(
                        __tmp_6.as_pointer(),
                        ((e.as_pointer()).bind_lvalue_const(),)
                    )
                );
                remove_if_10(
                    __tmp_4.as_pointer(),
                    ParameterObject::bind(__tmp_5.as_pointer()),
                    ParameterObject::bind(__tmp_6.as_pointer()),
                    FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(
                        |m: LvalueRef<Const<M>>| -> bool {
                            {
                                let m = m.const_cast();
                                return (field!(m, v).read() % 2) == 0;
                            }
                        },
                    ),
                )
            }))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            (match (temporary!(__tmp_8 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_7,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (e.as_pointer()).bind_lvalue_const(),
                            ((__tmp_7).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (e.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_9, {
                temporary!(__tmp_10 = Rc::new(RefCell::new((v).begin())));
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        __tmp_11.as_pointer(),
                        ((e.as_pointer()).bind_lvalue_const(),)
                    )
                );
                remove_11(
                    __tmp_9.as_pointer(),
                    ParameterObject::bind(__tmp_10.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                    LvalueRef::bind((v).element(0_usize)),
                )
            }))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            (match (temporary!(__tmp_13 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_12,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (e.as_pointer()).bind_lvalue_const(),
                            ((__tmp_12).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_14 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_15,
                Constructor::construct(
                    __tmp_15.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            reverse_12(
                ParameterObject::bind(__tmp_14.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_16 = Rc::new(RefCell::new((v).begin())))).bind_parameter_object();
            let __last = (temporary!(
                __tmp_17,
                Constructor::construct(
                    __tmp_17.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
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
            let __at = |__i: isize| -> Ptr<M> {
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
        temporary!(__tmp_18: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<M>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_18 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_19, {
                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                    Addition::addition(
                        __tmp_19.as_pointer(),
                        (temporary!(__tmp_20 = Rc::new(RefCell::new((v).begin()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(
                    __tmp_21,
                    Constructor::construct(
                        __tmp_21.as_pointer(),
                        ((e.as_pointer()).bind_lvalue_const(),)
                    )
                );
                rotate_13(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_18.as_pointer()),
                    ParameterObject::bind(__tmp_19.as_pointer()),
                    ParameterObject::bind(__tmp_21.as_pointer()),
                )
            };
        }
    };
    object!(m, RandomAccessIterator<M>, |m| {
        temporary!(__tmp_22: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_22 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_23,
                Constructor::construct(
                    __tmp_23.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            partition_14(
                m.clone(),
                ParameterObject::bind(__tmp_22.as_pointer()),
                ParameterObject::bind(__tmp_23.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(|m: LvalueRef<Const<M>>| -> bool {
                    {
                        let m = m.const_cast();
                        return field!(m, v).read() > 7;
                    }
                }),
            )
        }
    });
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d ",
            (match (temporary!(__tmp_25 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_24,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (m.as_pointer()).bind_lvalue_const(),
                            ((__tmp_24).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_27,
                Constructor::construct(
                    __tmp_27.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            stable_sort_15(
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<M>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_28 = Rc::new(RefCell::new((v).begin())));
                temporary!(
                    __tmp_29,
                    Constructor::construct(
                        __tmp_29.as_pointer(),
                        ((e.as_pointer()).bind_lvalue_const(),)
                    )
                );
                stable_partition_16(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_28.as_pointer()),
                    ParameterObject::bind(__tmp_29.as_pointer()),
                    FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(
                        |m: LvalueRef<Const<M>>| -> bool {
                            {
                                let m = m.const_cast();
                                return (field!(m, v).read() % 3) == 0;
                            }
                        },
                    ),
                )
            };
        }
    };
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_32,
                Constructor::construct(
                    __tmp_32.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            inplace_merge_17(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                ParameterObject::bind(__tmp_32.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_33 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_34,
                Constructor::construct(
                    __tmp_34.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_18(
                ParameterObject::bind(__tmp_33.as_pointer()),
                ParameterObject::bind(__tmp_34.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_35 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_36,
                Constructor::construct(
                    __tmp_36.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            pop_heap_19(
                ParameterObject::bind(__tmp_35.as_pointer()),
                ParameterObject::bind(__tmp_36.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_37 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_38, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Addition::addition(
                    __tmp_38.as_pointer(),
                    (temporary!(__tmp_39 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(
                __tmp_40,
                Constructor::construct(
                    __tmp_40.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            nth_element_20(
                ParameterObject::bind(__tmp_37.as_pointer()),
                ParameterObject::bind(__tmp_38.as_pointer()),
                ParameterObject::bind(__tmp_40.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_41: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new((v).begin())));
            temporary!(
                __tmp_42,
                Constructor::construct(
                    __tmp_42.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_43,
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(
                    __tmp_43.as_pointer(),
                    1_u64
                )
            );
            shuffle_21(
                ParameterObject::bind(__tmp_41.as_pointer()),
                ParameterObject::bind(__tmp_42.as_pointer()),
                RvalueRef::bind(__tmp_43.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_44 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_45, {
                let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                Addition::addition(
                    __tmp_45.as_pointer(),
                    (temporary!(__tmp_46 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(
                __tmp_47,
                Constructor::construct(
                    __tmp_47.as_pointer(),
                    ((e.as_pointer()).bind_lvalue_const(),)
                )
            );
            partial_sort_22(
                ParameterObject::bind(__tmp_44.as_pointer()),
                ParameterObject::bind(__tmp_45.as_pointer()),
                ParameterObject::bind(__tmp_47.as_pointer()),
            )
        }
    };
    printf!(
        b"%d %d\n",
        field!((v).element(0_usize), v).read(),
        live_7.with(|rc| *rc.borrow())
    );
    0
}
pub fn advance_by_23(
    it: LvalueRef<RandomAccessIterator<M>>,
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
pub fn advance_24(it: LvalueRef<RandomAccessIterator<M>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_23(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_25(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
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
pub fn distance_26(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_48: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_49: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_48,
                Constructor::construct(
                    __tmp_48.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_49,
                Constructor::construct(
                    __tmp_49.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_25(
                ParameterObject::bind(__tmp_48.as_pointer()),
                ParameterObject::bind(__tmp_49.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn iter_swap_27(
    a: ParameterObject<RandomAccessIterator<M>>,
    b: ParameterObject<RandomAccessIterator<M>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn remove_11(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    value: LvalueRef<Const<M>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!({
        operator_eq_8(
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind((value).clone()),
        )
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
    object!(out, RandomAccessIterator<M>, |out| Constructor::construct(
        out.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                operator_eq_8(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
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
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn remove_if_10(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<M>>) -> bool>> = Rc::new(RefCell::new(pred));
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
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<M>, |out| Constructor::construct(
        out.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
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
    Constructor::construct(__return.clone(), ((out.as_pointer()).bind_rvalue(),));
    return;
}
pub fn reverse_12(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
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
        {
            temporary!(__tmp_50: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_51: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_50,
                    Constructor::construct(
                        __tmp_50.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        __tmp_51.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                iter_swap_27(
                    ParameterObject::bind(__tmp_50.as_pointer()),
                    ParameterObject::bind(__tmp_51.as_pointer()),
                )
            }
        };
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn rotate_13(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<M>, |write| {
        Constructor::construct(write.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<M>, |next_read| {
        Constructor::construct(next_read.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(
            read,
            RandomAccessIterator<M>,
            |read| Constructor::construct(read.clone(), (((middle).clone()).bind_lvalue_const(),))
        );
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
                {
                    temporary!(__tmp_52: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_53: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_52,
                            Constructor::construct(
                                __tmp_52.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_53,
                            Constructor::construct(
                                __tmp_53.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_27(
                            ParameterObject::bind(__tmp_52.as_pointer()),
                            ParameterObject::bind(__tmp_53.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    object!(result, RandomAccessIterator<M>, |result| {
        Constructor::construct(result.clone(), ((write.as_pointer()).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (write.as_pointer()).bind_lvalue_const(),
        (next_read.as_pointer()).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<M>, |next_middle| {
            Constructor::construct(
                next_middle.clone(),
                ((next_read.as_pointer()).bind_lvalue_const(),),
            )
        });
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            object!(
                read,
                RandomAccessIterator<M>,
                |read| Constructor::construct(
                    read.clone(),
                    ((next_middle.as_pointer()).bind_lvalue_const(),)
                )
            );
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
                    {
                        temporary!(__tmp_54: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_55: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_54,
                                Constructor::construct(
                                    __tmp_54.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_55,
                                Constructor::construct(
                                    __tmp_55.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_27(
                                ParameterObject::bind(__tmp_54.as_pointer()),
                                ParameterObject::bind(__tmp_55.as_pointer()),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
                PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
    }
    Constructor::construct(
        __return.clone(),
        ((result.as_pointer()).bind_lvalue_const(),),
    );
    return;
}
pub fn partition_14(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<M>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
        it.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (*pred.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
                ))
            } {
                {
                    temporary!(__tmp_56: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_57: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_56,
                            Constructor::construct(
                                __tmp_56.as_pointer(),
                                (((first).clone()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_57,
                            Constructor::construct(
                                __tmp_57.as_pointer(),
                                ((it.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_27(
                            ParameterObject::bind(__tmp_56.as_pointer()),
                            ParameterObject::bind(__tmp_57.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
            }
        }
        PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn partition_halves_28(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    pred: LvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> bool>>,
    mut n: i64,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred = pred.as_pointer();
    if n == 1_i64 {
        Constructor::construct(
            __return.clone(),
            ((if {
                ({ (*pred.upgrade().deref()).clone() }).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            } {
                (last).clone()
            } else {
                (first).clone()
            })
            .bind_lvalue_const(),),
        );
        return;
    }
    object!(middle, RandomAccessIterator<M>, |middle| {
        Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        advance_24(LvalueRef::bind(middle.as_pointer()), n / 2_i64)
    };
    object!(begin, RandomAccessIterator<M>, |begin| {
        temporary!(__tmp_58: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_58,
                Constructor::construct(
                    __tmp_58.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_59,
                Constructor::construct(
                    __tmp_59.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            partition_halves_28(
                begin.clone(),
                ParameterObject::bind(__tmp_58.as_pointer()),
                ParameterObject::bind(__tmp_59.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n / 2_i64,
            )
        }
    });
    object!(end, RandomAccessIterator<M>, |end| {
        temporary!(__tmp_60: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_60,
                Constructor::construct(
                    __tmp_60.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_61,
                Constructor::construct(
                    __tmp_61.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_28(
                end.clone(),
                ParameterObject::bind(__tmp_60.as_pointer()),
                ParameterObject::bind(__tmp_61.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n - (n / 2_i64),
            )
        }
    });
    {
        temporary!(__tmp_62: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_62,
                Constructor::construct(
                    __tmp_62.as_pointer(),
                    ((begin.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_63,
                Constructor::construct(
                    __tmp_63.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_64,
                Constructor::construct(
                    __tmp_64.as_pointer(),
                    ((end.as_pointer()).bind_lvalue_const(),)
                )
            );
            rotate_13(
                __return.clone(),
                ParameterObject::bind(__tmp_62.as_pointer()),
                ParameterObject::bind(__tmp_63.as_pointer()),
                ParameterObject::bind(__tmp_64.as_pointer()),
            )
        }
    };
    return;
}
pub fn stable_partition_16(
    __return: Ptr<RandomAccessIterator<M>>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<M>>) -> bool>> = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_65: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_65,
                Constructor::construct(
                    __tmp_65.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_66,
                Constructor::construct(
                    __tmp_66.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_28(
                __return.clone(),
                ParameterObject::bind(__tmp_65.as_pointer()),
                ParameterObject::bind(__tmp_66.as_pointer()),
                LvalueRef::bind(pred.as_pointer()),
                ({
                    temporary!(
                        __tmp_67,
                        Constructor::construct(
                            __tmp_67.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_68,
                        Constructor::construct(
                            __tmp_68.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_67.as_pointer()),
                        ParameterObject::bind(__tmp_68.as_pointer()),
                    )
                }) as i64,
            )
        }
    };
    return;
}
pub fn merge_ranges_29(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    let comp = comp.as_pointer();
    if (n1 == 0_i64) || (n2 == 0_i64) {
        return;
    }
    if (n1 + n2) == 2_i64 {
        if {
            cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                LvalueRef::bind((comp).clone()),
                LvalueRef::bind(
                    (Indirection::indirection(((middle).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),
            )
        } {
            {
                temporary!(__tmp_69: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_70: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_69,
                        Constructor::construct(
                            __tmp_69.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_70,
                        Constructor::construct(
                            __tmp_70.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    iter_swap_27(
                        ParameterObject::bind(__tmp_69.as_pointer()),
                        ParameterObject::bind(__tmp_70.as_pointer()),
                    )
                }
            };
        };
        return;
    }
    object!(
        cut1,
        RandomAccessIterator<M>,
        |cut1| Constructor::construct(cut1.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    object!(
        cut2,
        RandomAccessIterator<M>,
        |cut2| Constructor::construct(cut2.clone(), (((middle).clone()).bind_lvalue_const(),))
    );
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if n1 > n2 {
        half1 = n1 / 2_i64;
        {
            advance_24(LvalueRef::bind(cut1.as_pointer()), half1)
        };
        {
            let mut n: i64 = n2;
            'loop_: while n > 0_i64 {
                object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
                    it.clone(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                ));
                {
                    advance_24(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if {
                    cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                        LvalueRef::bind((comp).clone()),
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((cut1.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    half2 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign(
                        (cut2.as_pointer()).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer();
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = n2 / 2_i64;
        {
            advance_24(LvalueRef::bind(cut2.as_pointer()), half2)
        };
        {
            let mut n: i64 = n1;
            'loop_: while n > 0_i64 {
                object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
                    it.clone(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                ));
                {
                    advance_24(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if !({
                    cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                        LvalueRef::bind((comp).clone()),
                        LvalueRef::bind(
                            (Indirection::indirection((cut2.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    half1 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign(
                        (cut1.as_pointer()).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer();
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    object!(next, RandomAccessIterator<M>, |next| {
        temporary!(__tmp_71: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_71,
                Constructor::construct(
                    __tmp_71.as_pointer(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_72,
                Constructor::construct(
                    __tmp_72.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_73,
                Constructor::construct(
                    __tmp_73.as_pointer(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                )
            );
            rotate_13(
                next.clone(),
                ParameterObject::bind(__tmp_71.as_pointer()),
                ParameterObject::bind(__tmp_72.as_pointer()),
                ParameterObject::bind(__tmp_73.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_74: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_74,
                Constructor::construct(
                    __tmp_74.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_75,
                Constructor::construct(
                    __tmp_75.as_pointer(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_76,
                Constructor::construct(
                    __tmp_76.as_pointer(),
                    ((next.as_pointer()).bind_lvalue_const(),)
                )
            );
            merge_ranges_29(
                ParameterObject::bind(__tmp_74.as_pointer()),
                ParameterObject::bind(__tmp_75.as_pointer()),
                ParameterObject::bind(__tmp_76.as_pointer()),
                half1,
                half2,
                LvalueRef::bind((comp).clone()),
            )
        }
    };
    {
        temporary!(__tmp_77: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_77,
                Constructor::construct(
                    __tmp_77.as_pointer(),
                    ((next.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_78,
                Constructor::construct(
                    __tmp_78.as_pointer(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_79,
                Constructor::construct(
                    __tmp_79.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            merge_ranges_29(
                ParameterObject::bind(__tmp_77.as_pointer()),
                ParameterObject::bind(__tmp_78.as_pointer()),
                ParameterObject::bind(__tmp_79.as_pointer()),
                n1 - half1,
                n2 - half2,
                LvalueRef::bind((comp).clone()),
            )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_LessElements {}
impl cpp2rust_library_LessElements {
    pub fn operator_call_1_struct_M_struct_M(
        this: LvalueRef<Self>,
        a: LvalueRef<M>,
        b: LvalueRef<M>,
    ) -> bool {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { operator_lt_9(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
    }
}
pub fn inplace_merge_17(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    let comp: Value<cpp2rust_library_LessElements> =
        Rc::new(RefCell::new(<cpp2rust_library_LessElements>::default()));
    {
        temporary!(__tmp_80: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_80,
                Constructor::construct(
                    __tmp_80.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_81,
                Constructor::construct(
                    __tmp_81.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_82,
                Constructor::construct(
                    __tmp_82.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            merge_ranges_29(
                ParameterObject::bind(__tmp_80.as_pointer()),
                ParameterObject::bind(__tmp_81.as_pointer()),
                ParameterObject::bind(__tmp_82.as_pointer()),
                ({
                    temporary!(
                        __tmp_83,
                        Constructor::construct(
                            __tmp_83.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_84,
                        Constructor::construct(
                            __tmp_84.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_83.as_pointer()),
                        ParameterObject::bind(__tmp_84.as_pointer()),
                    )
                }) as i64,
                ({
                    temporary!(
                        __tmp_85,
                        Constructor::construct(
                            __tmp_85.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_86,
                        Constructor::construct(
                            __tmp_86.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_85.as_pointer()),
                        ParameterObject::bind(__tmp_86.as_pointer()),
                    )
                }) as i64,
                LvalueRef::bind(comp.as_pointer()),
            )
        }
    };
}
pub fn heap_rise_30(
    first: ParameterObject<RandomAccessIterator<M>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<M>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            operator_lt_9(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = parent;
    }
    assign!(
        *{
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        } = RvalueRef(value)
    );
}
pub fn heap_adjust_31(
    first: ParameterObject<RandomAccessIterator<M>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<M>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            operator_lt_9(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_87,
                Constructor::construct(
                    __tmp_87.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_30(
                ParameterObject::bind(__tmp_87.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn pop_heap_19(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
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
        object!(
            value,
            M::constructor_2(RvalueRef::bind({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        );
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        {
            temporary!(__tmp_88: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_88,
                    Constructor::construct(
                        __tmp_88.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_31(
                    ParameterObject::bind(__tmp_88.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn make_heap_18(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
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
            object!(
                value,
                M::constructor_2(RvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }))
            );
            {
                temporary!(__tmp_89: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_89,
                        Constructor::construct(
                            __tmp_89.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_31(
                        ParameterObject::bind(__tmp_89.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn sort_heap_32(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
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
                temporary!(__tmp_90: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_91: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_90,
                        Constructor::construct(
                            __tmp_90.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_91,
                        Constructor::construct(
                            __tmp_91.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_19(
                        ParameterObject::bind(__tmp_90.as_pointer()),
                        ParameterObject::bind(__tmp_91.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn stable_sort_15(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_92: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_93: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_92,
                Constructor::construct(
                    __tmp_92.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_93,
                Constructor::construct(
                    __tmp_93.as_pointer(),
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
            let __at = |__i: isize| -> Ptr<M> {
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
pub fn partial_sort_22(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_94: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_95: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_94,
                Constructor::construct(
                    __tmp_94.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_95,
                Constructor::construct(
                    __tmp_95.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_18(
                ParameterObject::bind(__tmp_94.as_pointer()),
                ParameterObject::bind(__tmp_95.as_pointer()),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
            it.clone(),
            (((middle).clone()).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    operator_lt_9(
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    object!(
                        value,
                        M::constructor_2(RvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer()
                        ))
                    );
                    assign!(
                        *(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer() = RvalueRef(
                            *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                        )
                    );
                    {
                        temporary!(__tmp_96: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_96,
                                Constructor::construct(
                                    __tmp_96.as_pointer(),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            heap_adjust_31(
                                ParameterObject::bind(__tmp_96.as_pointer()),
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                LvalueRef::bind(value.as_pointer()),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_97,
                Constructor::construct(
                    __tmp_97.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_98,
                Constructor::construct(
                    __tmp_98.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_32(
                ParameterObject::bind(__tmp_97.as_pointer()),
                ParameterObject::bind(__tmp_98.as_pointer()),
            )
        }
    };
}
pub fn nth_element_20(
    first: ParameterObject<RandomAccessIterator<M>>,
    nth: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_pointer();
    let nth = nth.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_99: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_99,
                Constructor::construct(
                    __tmp_99.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_100,
                Constructor::construct(
                    __tmp_100.as_pointer(),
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
            let __at = |__i: isize| -> Ptr<M> {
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
pub fn shuffle_21(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    g: RvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let g = g.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return;
    }
    let mut size: u64 = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    }) as u64;
    let mut generated: u64 =
        ((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }) as u64)
            as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
    let mut i: u64 = 1_u64;
    if (generated).wrapping_div(size) >= size {
        if (size).wrapping_rem(2_u64) == 0_u64 {
            let mut j: u64 = { __random_up_to_2(LvalueRef::bind((g).clone()), 1_u64) };
            {
                temporary!(__tmp_101: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_102: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_101, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_101.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_102, {
                        let __n: Value<isize> = Rc::new(RefCell::new(j as isize));
                        Addition::addition(
                            __tmp_102.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_27(
                        ParameterObject::bind(__tmp_101.as_pointer()),
                        ParameterObject::bind(__tmp_102.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while i < size {
            let mut x: u64 = {
                __random_up_to_2(
                    LvalueRef::bind((g).clone()),
                    (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                        .wrapping_sub(1_u64),
                )
            };
            {
                temporary!(__tmp_103: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_104: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_103, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_103.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_104, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_div((i).wrapping_add(2_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_104.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_27(
                        ParameterObject::bind(__tmp_103.as_pointer()),
                        ParameterObject::bind(__tmp_104.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_105: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_106: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_105, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_105.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_106, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_rem((i).wrapping_add(1_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_106.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_27(
                        ParameterObject::bind(__tmp_105.as_pointer()),
                        ParameterObject::bind(__tmp_106.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while i < size {
        'for_body: {
            {
                temporary!(__tmp_107: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_108: Value<RandomAccessIterator<M> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_107, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_107.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_108, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ({ __random_up_to_2(LvalueRef::bind((g).clone()), i) }) as isize,
                        ));
                        Addition::addition(
                            __tmp_108.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_27(
                        ParameterObject::bind(__tmp_107.as_pointer()),
                        ParameterObject::bind(__tmp_108.as_pointer()),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub fn allocator_allocate_33(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_34(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_35(
    self_: LvalueRef<CxxAllocator<M>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<M> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<M> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_36(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_max_size_37(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_38(_a0: LvalueRef<Const<CxxAllocator<M>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_39(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(0_u32);
        __p
    };
}
pub fn allocator_construct_40(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_41(
    _a0: LvalueRef<CxxAllocator<M>>,
    mut object: Ptr<M>,
    args: RvalueRef<M>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<M>();
        M::constructor_2(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_42(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_43(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_44(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_45(_a0: LvalueRef<CxxAllocator<M>>, mut object: Ptr<M>) {
    let _a0 = _a0.as_pointer();
    {
        <M as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for M {
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            M::constructor_1(__p.clone(), args.read());
            __p
        });
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>> for M {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write({ operator_eq_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for M {
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_lt_9(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Constructor<(RvalueRef<Self>,)> for M {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        M::constructor_2(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = live_7.with(|_| ());
}
