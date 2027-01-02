#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __random_below_0(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let mut product: u128 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut (*g)),
        ) as u64) as u128)
            .wrapping_mul(range as u128);
    let mut low: u64 = product as u64;
    if (low) < (range) {
        let threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return ((product) >> (64 as i32)) as u64;
}
pub unsafe fn __random_below_1(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u32,
) -> u32 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let mut product: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind(&raw mut (*g)),
        ) as u32) as u64)
            .wrapping_mul(range as u64);
    let mut low: u32 = product as u32;
    if (low) < (range) {
        let threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return ((product) >> (32 as i32)) as u32;
}
pub unsafe fn __random_up_to_2(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    let generated: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as u64)
            as u64)
            .wrapping_sub(
                (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                    as u64,
            );
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 =
            (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind(&raw mut (*g)),
            ) as u64)
                .wrapping_sub(
                    (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min()
                        as u64) as u64,
                );
        'loop_: while (result) >= (end) {
            result = (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_2(
                LvalueRef::bind(g),
                (range).wrapping_div(n),
            ));
            let result : u64 = ( high ) . wrapping_add (   (   std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) as u64 ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
        LvalueRef::bind(&raw mut (*g)),
    ) as u64)
        .wrapping_sub(
            (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                as u64,
        );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    pub unsafe fn min() -> u64 {
        return if (0_u64) == (0_u64) { 1 } else { 0 } as u64;
    }
    pub unsafe fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub unsafe fn constructor_2(this: *mut Self, mut value: u64) {
        (&raw mut (*this).x_).write(0_u64);
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
            LvalueRef::bind(this),
            value,
        );
    }
    pub unsafe fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        (*this).x_ =
            if ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(0_u64))
                == (0_u64))
                && ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(
                    value,
                )) == (0_u64))
            {
                1_u64
            } else {
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value)
            };
    }
    pub unsafe fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_ptr()
            as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
        {
            (*this).x_ = (((((48271_u64 as u128) as u128).wrapping_mul((*this).x_ as u128))
                .wrapping_add(0_u64 as u128))
            .wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u128,
            )) as u64;
        }
        return (*this).x_;
    }
    unsafe fn __mod(mut value: u64) -> u64 {
        return if (2147483647_u64) == (0_u64) {
            value
        } else {
            (value).wrapping_rem(
                (if (2147483647_u64) == (0_u64) {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
pub unsafe fn operator_eq_8(a: LvalueRef<Const<M>>, b: LvalueRef<Const<M>>) -> bool {
    let a = a.as_ptr() as *const M;
    let b = b.as_ptr() as *const M;
    return ((*a).v) == ((*b).v);
}
pub unsafe fn operator_lt_9(a: LvalueRef<Const<M>>, b: LvalueRef<Const<M>>) -> bool {
    let a = a.as_ptr() as *const M;
    let b = b.as_ptr() as *const M;
    return ((*a).v) < ((*b).v);
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct M {
    pub v: i32,
}
impl M {
    pub unsafe fn constructor_1(this: *mut Self, mut v: i32) {
        (&raw mut (*this).v).write(v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_7)).prefix_inc();
    }
    pub unsafe fn constructor_2(this: *mut Self, o: RvalueRef<M>) {
        let o = o.as_ptr() as *mut M;
        (&raw mut (*this).v).write((*o).v);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_7)).prefix_inc();
    }
}
impl MoveAssignable for M {
    unsafe fn move_assign(this: LvalueRef<Self>, o: RvalueRef<M>) -> LvalueRef<M> {
        let this = this.as_ptr() as *mut M;
        let o = o.as_ptr() as *mut M;
        (*this).v = (*o).v;
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for M {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut M;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut live_7)).prefix_dec();
    }
}
pub static mut live_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<M>, |v| Constructor::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (50) {
            'for_body: {
                &mut *CxxVector::emplace_back(
                    (&mut v).bind_lvalue(),
                    (<RvalueRef<i32>>::bind(&mut ((i) / (3))),),
                );
            }
            i.prefix_inc();
        }
    }
    object!(e, RandomAccessIterator<M>, |e| {
        temporary!(__tmp_0: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(__tmp_0 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_1 = (v).end()))
                .bind_parameter_object()
                .as_ptr();
            if Cpp17EqualityComparable::is_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                Constructor::construct(e, (__last.bind_rvalue(),));
            } else {
                Constructor::construct(e, (__it.bind_lvalue_const(),));
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((e).bind_lvalue_const()),
                        Indirection::indirection(__it.bind_lvalue_const()),
                    ) {
                        PrefixIncrement::prefix_increment((e).bind_lvalue());
                        MoveAssignable::move_assign(
                            Indirection::indirection((e).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const())
                                .as_ptr()
                                .bind_rvalue(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                PrefixIncrement::prefix_increment((e).bind_lvalue());
            }
        }
    });
    {
        temporary!(__tmp_3: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_3 = (v).begin()) as *const RandomAccessIterator<M>,) {
                (__tmp_2,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut e).bind_lvalue_const(),
                        (__tmp_2).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_5: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut e).bind_lvalue(),
            (temporary!(__tmp_4, {
                temporary!(__tmp_5 = (v).begin());
                temporary!(
                    __tmp_6,
                    Constructor::construct(&raw mut __tmp_6, ((&mut e).bind_lvalue_const(),))
                );
                remove_if_10(
                    &raw mut __tmp_4,
                    ParameterObject::bind(&mut __tmp_5),
                    ParameterObject::bind(&mut __tmp_6),
                    FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(
                        |m: LvalueRef<Const<M>>| -> bool {
                            unsafe {
                                let m = m.as_ptr() as *const M;
                                return (((*m).v) % (2)) == (0);
                            }
                        },
                    ),
                )
            }))
            .bind_rvalue(),
        )
        .as_ptr()
    };
    {
        temporary!(__tmp_8: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_8 = (v).begin()) as *const RandomAccessIterator<M>,) {
                (__tmp_7,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut e).bind_lvalue_const(),
                        (__tmp_7).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_10: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut e).bind_lvalue(),
            (temporary!(__tmp_9, {
                temporary!(__tmp_10 = (v).begin());
                temporary!(
                    __tmp_11,
                    Constructor::construct(&raw mut __tmp_11, ((&mut e).bind_lvalue_const(),))
                );
                let _value: *const M = &(*(v).element(0_usize));
                remove_11(
                    &raw mut __tmp_9,
                    ParameterObject::bind(&mut __tmp_10),
                    ParameterObject::bind(&mut __tmp_11),
                    LvalueRef::bind(_value),
                )
            }))
            .bind_rvalue(),
        )
        .as_ptr()
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_13 = (v).begin()) as *const RandomAccessIterator<M>,) {
                (__tmp_12,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut e).bind_lvalue_const(),
                        (__tmp_12).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_14: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_14 = (v).begin());
            temporary!(
                __tmp_15,
                Constructor::construct(&raw mut __tmp_15, ((&mut e).bind_lvalue_const(),))
            );
            reverse_12(
                ParameterObject::bind(&mut __tmp_14),
                ParameterObject::bind(&mut __tmp_15),
            )
        }
    };
    {
        temporary!(__tmp_16: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_16 = (v).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(
                __tmp_17,
                Constructor::construct(&raw mut __tmp_17, ((&mut e).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut M {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const M;
                let __b = __at(__y) as *const M;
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
        temporary!(__tmp_18: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<M> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_18 = (v).begin());
                temporary!(
                    __tmp_19,
                    Addition::addition(
                        &raw mut __tmp_19,
                        (temporary!(__tmp_20 = (v).begin())).bind_lvalue_const(),
                        (&(2_isize)).bind_lvalue_const()
                    )
                );
                temporary!(
                    __tmp_21,
                    Constructor::construct(&raw mut __tmp_21, ((&mut e).bind_lvalue_const(),))
                );
                rotate_13(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_18),
                    ParameterObject::bind(&mut __tmp_19),
                    ParameterObject::bind(&mut __tmp_21),
                )
            };
        }
    };
    object!(m, RandomAccessIterator<M>, |m| {
        temporary!(__tmp_22: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_22 = (v).begin());
            temporary!(
                __tmp_23,
                Constructor::construct(&raw mut __tmp_23, ((&mut e).bind_lvalue_const(),))
            );
            partition_14(
                m,
                ParameterObject::bind(&mut __tmp_22),
                ParameterObject::bind(&mut __tmp_23),
                FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(|m: LvalueRef<Const<M>>| -> bool {
                    unsafe {
                        let m = m.as_ptr() as *const M;
                        return ((*m).v) > (7);
                    }
                }),
            )
        }
    });
    {
        temporary!(__tmp_25: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_25 = (v).begin()) as *const RandomAccessIterator<M>,) {
                (__tmp_24,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut m).bind_lvalue_const(),
                        (__tmp_24).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
        )
    };
    {
        temporary!(__tmp_26: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_26 = (v).begin());
            temporary!(
                __tmp_27,
                Constructor::construct(&raw mut __tmp_27, ((&mut e).bind_lvalue_const(),))
            );
            stable_sort_15(
                ParameterObject::bind(&mut __tmp_26),
                ParameterObject::bind(&mut __tmp_27),
            )
        }
    };
    {
        temporary!(__tmp_28: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<M> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_28 = (v).begin());
                temporary!(
                    __tmp_29,
                    Constructor::construct(&raw mut __tmp_29, ((&mut e).bind_lvalue_const(),))
                );
                stable_partition_16(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_28),
                    ParameterObject::bind(&mut __tmp_29),
                    FnPtr::<fn(LvalueRef<Const<M>>) -> bool>::new(
                        |m: LvalueRef<Const<M>>| -> bool {
                            unsafe {
                                let m = m.as_ptr() as *const M;
                                return (((*m).v) % (3)) == (0);
                            }
                        },
                    ),
                )
            };
        }
    };
    {
        temporary!(__tmp_30: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_30 = (v).begin());
            temporary!(__tmp_31 = (v).begin());
            temporary!(
                __tmp_32,
                Constructor::construct(&raw mut __tmp_32, ((&mut e).bind_lvalue_const(),))
            );
            inplace_merge_17(
                ParameterObject::bind(&mut __tmp_30),
                ParameterObject::bind(&mut __tmp_31),
                ParameterObject::bind(&mut __tmp_32),
            )
        }
    };
    {
        temporary!(__tmp_33: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_33 = (v).begin());
            temporary!(
                __tmp_34,
                Constructor::construct(&raw mut __tmp_34, ((&mut e).bind_lvalue_const(),))
            );
            make_heap_18(
                ParameterObject::bind(&mut __tmp_33),
                ParameterObject::bind(&mut __tmp_34),
            )
        }
    };
    {
        temporary!(__tmp_35: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_35 = (v).begin());
            temporary!(
                __tmp_36,
                Constructor::construct(&raw mut __tmp_36, ((&mut e).bind_lvalue_const(),))
            );
            pop_heap_19(
                ParameterObject::bind(&mut __tmp_35),
                ParameterObject::bind(&mut __tmp_36),
            )
        }
    };
    {
        temporary!(__tmp_37: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_37 = (v).begin());
            temporary!(
                __tmp_38,
                Addition::addition(
                    &raw mut __tmp_38,
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            temporary!(
                __tmp_39,
                Constructor::construct(&raw mut __tmp_39, ((&mut e).bind_lvalue_const(),))
            );
            nth_element_20(
                ParameterObject::bind(&mut __tmp_37),
                ParameterObject::bind(&mut __tmp_38),
                ParameterObject::bind(&mut __tmp_39),
            )
        }
    };
    {
        temporary!(__tmp_40: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_40 = (v).begin());
            temporary!(
                __tmp_41,
                Constructor::construct(&raw mut __tmp_41, ((&mut e).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_42,
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(
                    &raw mut __tmp_42,
                    1_u64
                )
            );
            shuffle_21(
                ParameterObject::bind(&mut __tmp_40),
                ParameterObject::bind(&mut __tmp_41),
                RvalueRef::bind(&mut __tmp_42),
            )
        }
    };
    {
        temporary!(__tmp_43: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_43 = (v).begin());
            temporary!(
                __tmp_44,
                Addition::addition(
                    &raw mut __tmp_44,
                    (&mut ((v).begin())).bind_lvalue_const(),
                    (&(2_isize)).bind_lvalue_const()
                )
            );
            temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((&mut e).bind_lvalue_const(),))
            );
            partial_sort_22(
                ParameterObject::bind(&mut __tmp_43),
                ParameterObject::bind(&mut __tmp_44),
                ParameterObject::bind(&mut __tmp_45),
            )
        }
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(v).element(0_usize)).v,
        *std::cell::LazyCell::force_mut(&mut *&raw mut live_7),
    );
    0
}
pub unsafe fn advance_by_23(
    it: LvalueRef<RandomAccessIterator<M>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<M>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_24(it: LvalueRef<RandomAccessIterator<M>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<M>;
    advance_by_23(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_25(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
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
pub unsafe fn distance_26(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    {
        temporary!(__tmp_46: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_46,
                Constructor::construct(&raw mut __tmp_46, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_47,
                Constructor::construct(&raw mut __tmp_47, ((last).bind_lvalue_const(),))
            );
            distance_between_25(
                ParameterObject::bind(&mut __tmp_46),
                ParameterObject::bind(&mut __tmp_47),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn iter_swap_27(
    a: ParameterObject<RandomAccessIterator<M>>,
    b: ParameterObject<RandomAccessIterator<M>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<M>;
    let b = b.as_ptr() as *mut RandomAccessIterator<M>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut M).bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut M).bind_lvalue(),
    );
}
pub unsafe fn remove_11(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    value: LvalueRef<Const<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let value = value.as_ptr() as *const M;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!({
        let _a: *const M =
            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut M));
        operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(value))
    })) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<M>, |out| Constructor::construct(
        out,
        ((first).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !({
                let _a: *const M = &(*((Indirection::indirection((first).bind_lvalue_const()))
                    .as_ptr() as *mut M));
                operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(value))
            }) {
                {
                    let _o: *mut M = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut M));
                    assign!(
                        (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                            as *mut M)) = RvalueRef(*_o)
                    )
                };
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn remove_if_10(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (!(pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut M)),
    )))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(out, RandomAccessIterator<M>, |out| Constructor::construct(
        out,
        ((first).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if !(pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut M)),
            ))) {
                {
                    let _o: *mut M = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut M));
                    assign!(
                        (*((Indirection::indirection((&mut out).bind_lvalue_const())).as_ptr()
                            as *mut M)) = RvalueRef(*_o)
                    )
                };
                PrefixIncrement::prefix_increment((&mut out).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut out).bind_rvalue(),));
    return;
}
pub unsafe fn reverse_12(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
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
        {
            temporary!(__tmp_48: RandomAccessIterator<M> = ZeroInitialization::zero_init());
            temporary!(__tmp_49: RandomAccessIterator<M> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_48,
                    Constructor::construct(&raw mut __tmp_48, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_49,
                    Constructor::construct(&raw mut __tmp_49, ((last).bind_lvalue_const(),))
                );
                iter_swap_27(
                    ParameterObject::bind(&mut __tmp_48),
                    ParameterObject::bind(&mut __tmp_49),
                )
            }
        };
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn rotate_13(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<M>, |write| {
        Constructor::construct(write, ((first).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<M>, |next_read| {
        Constructor::construct(next_read, ((first).bind_lvalue_const(),))
    });
    {
        object!(
            read,
            RandomAccessIterator<M>,
            |read| Constructor::construct(read, ((middle).bind_lvalue_const(),))
        );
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
                {
                    temporary!(__tmp_50: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                    temporary!(__tmp_51: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_50,
                            Constructor::construct(
                                &raw mut __tmp_50,
                                ((&mut write).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_51,
                            Constructor::construct(
                                &raw mut __tmp_51,
                                ((&mut read).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_27(
                            ParameterObject::bind(&mut __tmp_50),
                            ParameterObject::bind(&mut __tmp_51),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    object!(result, RandomAccessIterator<M>, |result| {
        Constructor::construct(result, ((&mut write).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut write).bind_lvalue_const(),
        (&mut next_read).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<M>, |next_middle| {
            Constructor::construct(next_middle, ((&mut next_read).bind_lvalue_const(),))
        });
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            object!(
                read,
                RandomAccessIterator<M>,
                |read| Constructor::construct(read, ((&next_middle).bind_lvalue_const(),))
            );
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
                    {
                        temporary!(__tmp_52: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                        temporary!(__tmp_53: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_52,
                                Constructor::construct(
                                    &raw mut __tmp_52,
                                    ((&mut write).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_53,
                                Constructor::construct(
                                    &raw mut __tmp_53,
                                    ((&mut read).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_27(
                                ParameterObject::bind(&mut __tmp_52),
                                ParameterObject::bind(&mut __tmp_53),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
                }
                PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
            }
        }
    }
    Constructor::construct(__return, ((&result).bind_lvalue_const(),));
    return;
}
pub unsafe fn partition_14(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    )) && (pred.call(LvalueRef::bind(
        &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut M)),
    ))) {
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
        it,
        ((first).bind_lvalue_const(),)
    ));
    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut it).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(LvalueRef::bind(
                &(*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr() as *mut M)),
            )) {
                {
                    temporary!(__tmp_54: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                    temporary!(__tmp_55: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_54,
                            Constructor::construct(
                                &raw mut __tmp_54,
                                ((first).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_55,
                            Constructor::construct(
                                &raw mut __tmp_55,
                                ((&mut it).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_27(
                            ParameterObject::bind(&mut __tmp_54),
                            ParameterObject::bind(&mut __tmp_55),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
            }
        }
        PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((first).bind_rvalue(),));
    return;
}
pub unsafe fn partition_halves_28(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    pred: LvalueRef<FnPtr<fn(LvalueRef<Const<M>>) -> bool>>,
    mut n: i64,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let pred = pred.as_ptr() as *mut FnPtr<fn(LvalueRef<Const<M>>) -> bool>;
    if (n) == (1_i64) {
        Constructor::construct(
            __return,
            ((if (*pred).call(LvalueRef::bind(
                &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut M)),
            )) {
                last
            } else {
                first
            })
            .bind_lvalue_const(),),
        );
        return;
    }
    object!(middle, RandomAccessIterator<M>, |middle| {
        Constructor::construct(middle, ((first).bind_lvalue_const(),))
    });
    advance_24(LvalueRef::bind(&mut middle), (n) / (2_i64));
    object!(begin, RandomAccessIterator<M>, |begin| {
        temporary!(__tmp_56: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_57: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_56,
                Constructor::construct(&raw mut __tmp_56, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_57,
                Constructor::construct(&raw mut __tmp_57, ((&mut middle).bind_lvalue_const(),))
            );
            partition_halves_28(
                begin,
                ParameterObject::bind(&mut __tmp_56),
                ParameterObject::bind(&mut __tmp_57),
                LvalueRef::bind(pred),
                (n) / (2_i64),
            )
        }
    });
    object!(end, RandomAccessIterator<M>, |end| {
        temporary!(__tmp_58: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_58,
                Constructor::construct(&raw mut __tmp_58, ((&mut middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_59,
                Constructor::construct(&raw mut __tmp_59, ((last).bind_lvalue_const(),))
            );
            partition_halves_28(
                end,
                ParameterObject::bind(&mut __tmp_58),
                ParameterObject::bind(&mut __tmp_59),
                LvalueRef::bind(pred),
                (n) - ((n) / (2_i64)),
            )
        }
    });
    {
        temporary!(__tmp_60: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_60,
                Constructor::construct(&raw mut __tmp_60, ((&mut begin).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_61,
                Constructor::construct(&raw mut __tmp_61, ((&mut middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_62,
                Constructor::construct(&raw mut __tmp_62, ((&mut end).bind_lvalue_const(),))
            );
            rotate_13(
                __return,
                ParameterObject::bind(&mut __tmp_60),
                ParameterObject::bind(&mut __tmp_61),
                ParameterObject::bind(&mut __tmp_62),
            )
        }
    };
    return;
}
pub unsafe fn stable_partition_16(
    __return: *mut RandomAccessIterator<M>,
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut pred: FnPtr<fn(LvalueRef<Const<M>>) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_63: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_63,
                Constructor::construct(&raw mut __tmp_63, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_64,
                Constructor::construct(&raw mut __tmp_64, ((last).bind_lvalue_const(),))
            );
            let _n: i64 = ({
                temporary!(
                    __tmp_65,
                    Constructor::construct(&raw mut __tmp_65, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_66,
                    Constructor::construct(&raw mut __tmp_66, ((last).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_65),
                    ParameterObject::bind(&mut __tmp_66),
                )
            }) as i64;
            partition_halves_28(
                __return,
                ParameterObject::bind(&mut __tmp_63),
                ParameterObject::bind(&mut __tmp_64),
                LvalueRef::bind(&mut pred),
                _n,
            )
        }
    };
    return;
}
pub unsafe fn merge_ranges_29(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let comp = comp.as_ptr() as *mut cpp2rust_library_LessElements;
    if ((n1) == (0_i64)) || ((n2) == (0_i64)) {
        return;
    }
    if ((n1) + (n2)) == (2_i64) {
        if {
            let _a: *mut M = &mut (*((Indirection::indirection((middle).bind_lvalue_const()))
                .as_ptr() as *mut M));
            let _b: *mut M = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                .as_ptr() as *mut M));
            cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                LvalueRef::bind(&raw mut (*comp)),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            {
                temporary!(__tmp_67: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_68: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_67,
                        Constructor::construct(&raw mut __tmp_67, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_68,
                        Constructor::construct(&raw mut __tmp_68, ((middle).bind_lvalue_const(),))
                    );
                    iter_swap_27(
                        ParameterObject::bind(&mut __tmp_67),
                        ParameterObject::bind(&mut __tmp_68),
                    )
                }
            };
        };
        return;
    }
    object!(
        cut1,
        RandomAccessIterator<M>,
        |cut1| Constructor::construct(cut1, ((first).bind_lvalue_const(),))
    );
    object!(
        cut2,
        RandomAccessIterator<M>,
        |cut2| Constructor::construct(cut2, ((middle).bind_lvalue_const(),))
    );
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if (n1) > (n2) {
        half1 = (n1) / (2_i64);
        advance_24(LvalueRef::bind(&mut cut1), half1);
        {
            let mut n: i64 = n2;
            'loop_: while (n) > (0_i64) {
                object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
                    it,
                    ((&mut cut2).bind_lvalue_const(),)
                ));
                advance_24(LvalueRef::bind(&mut it), (n) / (2_i64));
                if {
                    let _a: *mut M =
                        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut M));
                    let _b: *mut M = &mut (*((Indirection::indirection(
                        (&mut cut1).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut M));
                    cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                        LvalueRef::bind(&raw mut (*comp)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    half2 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign(
                        (&mut cut2).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr())
                            .bind_lvalue_const(),
                    )
                    .as_ptr();
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = (n2) / (2_i64);
        advance_24(LvalueRef::bind(&mut cut2), half2);
        {
            let mut n: i64 = n1;
            'loop_: while (n) > (0_i64) {
                object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
                    it,
                    ((&mut cut1).bind_lvalue_const(),)
                ));
                advance_24(LvalueRef::bind(&mut it), (n) / (2_i64));
                if !({
                    let _a: *mut M = &mut (*((Indirection::indirection(
                        (&mut cut2).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut M));
                    let _b: *mut M =
                        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut M));
                    cpp2rust_library_LessElements::operator_call_1_struct_M_struct_M(
                        LvalueRef::bind(&raw mut (*comp)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    half1 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign(
                        (&mut cut1).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr())
                            .bind_lvalue_const(),
                    )
                    .as_ptr();
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    object!(next, RandomAccessIterator<M>, |next| {
        temporary!(__tmp_69: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_69,
                Constructor::construct(&raw mut __tmp_69, ((&mut cut1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_70,
                Constructor::construct(&raw mut __tmp_70, ((middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_71,
                Constructor::construct(&raw mut __tmp_71, ((&mut cut2).bind_lvalue_const(),))
            );
            rotate_13(
                next,
                ParameterObject::bind(&mut __tmp_69),
                ParameterObject::bind(&mut __tmp_70),
                ParameterObject::bind(&mut __tmp_71),
            )
        }
    });
    {
        temporary!(__tmp_72: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_73: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_74: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_72,
                Constructor::construct(&raw mut __tmp_72, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_73,
                Constructor::construct(&raw mut __tmp_73, ((&mut cut1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_74,
                Constructor::construct(&raw mut __tmp_74, ((&mut next).bind_lvalue_const(),))
            );
            merge_ranges_29(
                ParameterObject::bind(&mut __tmp_72),
                ParameterObject::bind(&mut __tmp_73),
                ParameterObject::bind(&mut __tmp_74),
                half1,
                half2,
                LvalueRef::bind(comp),
            )
        }
    };
    {
        temporary!(__tmp_75: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_77: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_75,
                Constructor::construct(&raw mut __tmp_75, ((&mut next).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_76,
                Constructor::construct(&raw mut __tmp_76, ((&mut cut2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_77,
                Constructor::construct(&raw mut __tmp_77, ((last).bind_lvalue_const(),))
            );
            merge_ranges_29(
                ParameterObject::bind(&mut __tmp_75),
                ParameterObject::bind(&mut __tmp_76),
                ParameterObject::bind(&mut __tmp_77),
                (n1) - (half1),
                (n2) - (half2),
                LvalueRef::bind(comp),
            )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_LessElements {
    __empty: EmptyObject,
}
impl cpp2rust_library_LessElements {
    pub unsafe fn operator_call_1_struct_M_struct_M(
        this: LvalueRef<Self>,
        a: LvalueRef<M>,
        b: LvalueRef<M>,
    ) -> bool {
        let this = this.as_ptr() as *mut cpp2rust_library_LessElements;
        let a = a.as_ptr() as *mut M;
        let b = b.as_ptr() as *mut M;
        return {
            let _a: *const M = a;
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(b))
        };
    }
}
pub unsafe fn inplace_merge_17(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let mut comp: cpp2rust_library_LessElements = <cpp2rust_library_LessElements>::default();
    {
        temporary!(__tmp_78: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_79: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_80: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_82: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_83: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_78,
                Constructor::construct(&raw mut __tmp_78, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_79,
                Constructor::construct(&raw mut __tmp_79, ((middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_80,
                Constructor::construct(&raw mut __tmp_80, ((last).bind_lvalue_const(),))
            );
            let _n1: i64 = ({
                temporary!(
                    __tmp_81,
                    Constructor::construct(&raw mut __tmp_81, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_82,
                    Constructor::construct(&raw mut __tmp_82, ((middle).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_81),
                    ParameterObject::bind(&mut __tmp_82),
                )
            }) as i64;
            let _n2: i64 = ({
                temporary!(
                    __tmp_83,
                    Constructor::construct(&raw mut __tmp_83, ((middle).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_84,
                    Constructor::construct(&raw mut __tmp_84, ((last).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_83),
                    ParameterObject::bind(&mut __tmp_84),
                )
            }) as i64;
            merge_ranges_29(
                ParameterObject::bind(&mut __tmp_78),
                ParameterObject::bind(&mut __tmp_79),
                ParameterObject::bind(&mut __tmp_80),
                _n1,
                _n2,
                LvalueRef::bind(&mut comp),
            )
        }
    };
}
pub unsafe fn heap_rise_30(
    first: ParameterObject<RandomAccessIterator<M>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<M>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let value = value.as_ptr() as *mut M;
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !({
            let _a: *const M = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(value))
        }) {
            break;
        }
        ({
            let _o: *mut M = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_o)
            )
        });
        hole = parent;
    }
    assign!(
        (*Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const()
        )
        .as_ptr()) = RvalueRef(*value)
    );
}
pub unsafe fn heap_adjust_31(
    first: ParameterObject<RandomAccessIterator<M>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<M>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let value = value.as_ptr() as *mut M;
    let mut top: i64 = hole;
    let mut child: i64 = ((2_i64) * (hole)) + (2_i64);
    'loop_: while (child) < (n) {
        if {
            let _a: *const M = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const M = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            child.prefix_dec();
        }
        ({
            let _o: *mut M = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_o)
            )
        });
        hole = child;
        child = ((2_i64) * (hole)) + (2_i64);
    }
    if (child) == (n) {
        {
            let _o: *mut M = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(((child) - (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_o)
            )
        };
        hole = (child) - (1_i64);
    }
    {
        temporary!(__tmp_85: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_85,
                Constructor::construct(&raw mut __tmp_85, ((first).bind_lvalue_const(),))
            );
            heap_rise_30(
                ParameterObject::bind(&mut __tmp_85),
                hole,
                top,
                LvalueRef::bind(value),
            )
        }
    };
}
pub unsafe fn pop_heap_19(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(
            value,
            M::constructor_2(RvalueRef::bind(
                &mut (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr())
            ))
        );
        {
            let _o: *mut M = &mut (*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr());
            assign!(
                (*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&((n) - (1_isize))).bind_lvalue_const()
                )
                .as_ptr()) = RvalueRef(*_o)
            )
        };
        {
            temporary!(__tmp_86: RandomAccessIterator<M> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_86,
                    Constructor::construct(&raw mut __tmp_86, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (n)) as i64;
                let _n: i64 = ((n) - (1_isize)) as i64;
                heap_adjust_31(
                    ParameterObject::bind(&mut __tmp_86),
                    _hole,
                    _n,
                    LvalueRef::bind(&mut value),
                )
            }
        };
    }
}
pub unsafe fn make_heap_18(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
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
        let mut i: isize = (n) / (2_isize);
        'loop_: while (i) > (0_isize) {
            i.prefix_dec();
            object!(
                value,
                M::constructor_2(RvalueRef::bind(
                    &mut (*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(i)).bind_lvalue_const()
                    )
                    .as_ptr())
                ))
            );
            {
                temporary!(__tmp_87: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_87,
                        Constructor::construct(&raw mut __tmp_87, ((first).bind_lvalue_const(),))
                    );
                    heap_adjust_31(
                        ParameterObject::bind(&mut __tmp_87),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(&mut value),
                    )
                }
            };
        }
    }
}
pub unsafe fn sort_heap_32(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    'loop_: while ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) > (1_isize)
    {
        'for_body: {
            {
                temporary!(__tmp_88: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_89: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_88,
                        Constructor::construct(&raw mut __tmp_88, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_89,
                        Constructor::construct(&raw mut __tmp_89, ((last).bind_lvalue_const(),))
                    );
                    pop_heap_19(
                        ParameterObject::bind(&mut __tmp_88),
                        ParameterObject::bind(&mut __tmp_89),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn stable_sort_15(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    {
        temporary!(__tmp_90: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_91: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_90,
                Constructor::construct(&raw mut __tmp_90, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_91,
                Constructor::construct(&raw mut __tmp_91, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut M {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const M;
                let __b = __at(__y) as *const M;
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
pub unsafe fn partial_sort_22(
    first: ParameterObject<RandomAccessIterator<M>>,
    middle: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    {
        temporary!(__tmp_92: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_92,
                Constructor::construct(&raw mut __tmp_92, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_93,
                Constructor::construct(&raw mut __tmp_93, ((middle).bind_lvalue_const(),))
            );
            make_heap_18(
                ParameterObject::bind(&mut __tmp_92),
                ParameterObject::bind(&mut __tmp_93),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<M>, |it| Constructor::construct(
            it,
            ((middle).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut it).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    let _a: *const M = &(*((Indirection::indirection((&mut it).bind_lvalue_const()))
                        .as_ptr() as *mut M));
                    let _b: *const M = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut M));
                    operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(_b))
                } {
                    object!(
                        value,
                        M::constructor_2(RvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut it).bind_lvalue_const()))
                                .as_ptr() as *mut M))
                        ))
                    );
                    {
                        let _o: *mut M = &mut (*((Indirection::indirection(
                            (first).bind_lvalue_const(),
                        ))
                        .as_ptr() as *mut M));
                        assign!(
                            (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                                as *mut M)) = RvalueRef(*_o)
                        )
                    };
                    {
                        temporary!(__tmp_94: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_94,
                                Constructor::construct(
                                    &raw mut __tmp_94,
                                    ((first).bind_lvalue_const(),)
                                )
                            );
                            let _hole: i64 = ({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (middle).bind_lvalue_const(),
                                );
                                __r
                            }) as i64;
                            let _n: i64 = ({
                                let mut __r: isize = 0;
                                Subtraction::subtraction(
                                    &raw mut __r,
                                    (middle).bind_lvalue_const(),
                                    (first).bind_lvalue_const(),
                                );
                                __r
                            }) as i64;
                            heap_adjust_31(
                                ParameterObject::bind(&mut __tmp_94),
                                _hole,
                                _n,
                                LvalueRef::bind(&mut value),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
        }
    }
    {
        temporary!(__tmp_95: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_95,
                Constructor::construct(&raw mut __tmp_95, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_96,
                Constructor::construct(&raw mut __tmp_96, ((middle).bind_lvalue_const(),))
            );
            sort_heap_32(
                ParameterObject::bind(&mut __tmp_95),
                ParameterObject::bind(&mut __tmp_96),
            )
        }
    };
}
pub unsafe fn nth_element_20(
    first: ParameterObject<RandomAccessIterator<M>>,
    nth: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let nth = nth.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    {
        temporary!(__tmp_97: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<M> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_97,
                Constructor::construct(&raw mut __tmp_97, ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_98,
                Constructor::construct(&raw mut __tmp_98, ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut M {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const M;
                let __b = __at(__y) as *const M;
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
pub unsafe fn shuffle_21(
    first: ParameterObject<RandomAccessIterator<M>>,
    last: ParameterObject<RandomAccessIterator<M>>,
    g: RvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<M>;
    let last = last.as_ptr() as *mut RandomAccessIterator<M>;
    let g = g.as_ptr() as *mut std_linear_congruential_engine_unsigned_long__48271__0__2147483647_;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    let size: u64 = ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) as u64;
    let generated: u64 =
        ((std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() as u64)
            as u64)
            .wrapping_sub(
                (std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() as u64)
                    as u64,
            );
    let mut i: u64 = 1_u64;
    if ((generated).wrapping_div(size)) >= (size) {
        if ((size).wrapping_rem(2_u64)) == (0_u64) {
            let j: u64 = __random_up_to_2(LvalueRef::bind(g), 1_u64);
            {
                temporary!(__tmp_99: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_100: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_99,
                        Addition::addition(
                            &raw mut __tmp_99,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_100,
                        Addition::addition(
                            &raw mut __tmp_100,
                            (first).bind_lvalue_const(),
                            (&(j as isize)).bind_lvalue_const()
                        )
                    );
                    iter_swap_27(
                        ParameterObject::bind(&mut __tmp_99),
                        ParameterObject::bind(&mut __tmp_100),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while (i) < (size) {
            let x: u64 = __random_up_to_2(
                LvalueRef::bind(g),
                (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                    .wrapping_sub(1_u64),
            );
            {
                temporary!(__tmp_101: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_102: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_101,
                        Addition::addition(
                            &raw mut __tmp_101,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_102,
                        Addition::addition(
                            &raw mut __tmp_102,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_div((i).wrapping_add(2_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_27(
                        ParameterObject::bind(&mut __tmp_101),
                        ParameterObject::bind(&mut __tmp_102),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_103: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_104: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_103,
                        Addition::addition(
                            &raw mut __tmp_103,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_104,
                        Addition::addition(
                            &raw mut __tmp_104,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_rem((i).wrapping_add(1_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_27(
                        ParameterObject::bind(&mut __tmp_103),
                        ParameterObject::bind(&mut __tmp_104),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while (i) < (size) {
        'for_body: {
            {
                temporary!(__tmp_105: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                temporary!(__tmp_106: RandomAccessIterator<M> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_105,
                        Addition::addition(
                            &raw mut __tmp_105,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_106,
                        Addition::addition(
                            &raw mut __tmp_106,
                            (first).bind_lvalue_const(),
                            (&(__random_up_to_2(LvalueRef::bind(g), i,) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_27(
                        ParameterObject::bind(&mut __tmp_105),
                        ParameterObject::bind(&mut __tmp_106),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub unsafe fn allocator_allocate_33(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u32>;
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_34(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_35(
    self_: LvalueRef<CxxAllocator<M>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut M {
    let self_ = self_.as_ptr() as *mut CxxAllocator<M>;
    return <CxxAllocator<M> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_36(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_37(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_38(_a0: LvalueRef<Const<CxxAllocator<M>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<M>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<M>() as u64) as usize;
}
pub unsafe fn allocator_construct_39(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_u32);
        __p
    };
}
pub unsafe fn allocator_construct_40(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_41(
    _a0: LvalueRef<CxxAllocator<M>>,
    mut object: *mut M,
    args: RvalueRef<M>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<M>;
    let args = args.as_ptr() as *mut M;
    {
        let __p: *mut M = (object as *mut ::libc::c_void).cast();
        M::constructor_2(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_42(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_43(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
}
pub unsafe fn allocator_destroy_44(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_45(_a0: LvalueRef<CxxAllocator<M>>, mut object: *mut M) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<M>;
    <M as Destructible>::destroy(LvalueRef::bind(&raw mut (*object)));
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker> for M {
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            M::constructor_1(__p, *args);
            __p
        });
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>> for M {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *mut Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_8(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for M {
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_9(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for M {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        M::constructor_2(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const live_7);
}
