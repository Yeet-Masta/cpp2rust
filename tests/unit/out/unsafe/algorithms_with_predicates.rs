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
pub struct std_reverse_iterator_const_int_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_int_ptr_ {
    pub unsafe fn constructor_2(this: *mut Self, mut base: *const i32) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std_reverse_iterator_const_int_ptr_;
        let mut position: *const i32 = (*this).base_;
        position.prefix_dec();
        return LvalueRef::bind(&(*position));
    }
    pub unsafe fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std_reverse_iterator_const_int_ptr_ {
        let this = this.as_ptr() as *const std_reverse_iterator_const_int_ptr_;
        return {
            let mut __v: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init();
            std_reverse_iterator_const_int_ptr_::constructor_2(
                &raw mut __v,
                (*this).base_.offset((n) as isize),
            );
            __v
        };
    }
}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_equal_to_int_ {
    __empty: EmptyObject,
}
impl std_equal_to_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_equal_to_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) == (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
pub unsafe fn cbegin_0(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> *const i32 {
    let cont_ = cont_.as_ptr() as *const CxxInitializerList<i32>;
    {
        temporary!(__tmp_0: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_0 = (*cont_).clone());
            begin_1(ParameterObject::bind(&mut __tmp_0))
        };
    };
}
pub unsafe fn cend_2(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> *const i32 {
    let cont_ = cont_.as_ptr() as *const CxxInitializerList<i32>;
    {
        temporary!(__tmp_1: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_1 = (*cont_).clone());
            end_3(ParameterObject::bind(&mut __tmp_1))
        };
    };
}
pub unsafe fn rbegin_4(
    il_: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let il_ = il_.as_ptr() as *mut CxxInitializerList<i32>;
    return {
        let mut __v: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_const_int_ptr_::constructor_2(&raw mut __v, (*il_).end());
        __v
    };
}
pub unsafe fn rend_5(
    il_: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let il_ = il_.as_ptr() as *mut CxxInitializerList<i32>;
    return {
        let mut __v: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_const_int_ptr_::constructor_2(&raw mut __v, (*il_).begin());
        __v
    };
}
pub unsafe fn size_6(cont_: LvalueRef<Const<CxxInitializerList<i32>>>) -> usize {
    let cont_ = cont_.as_ptr() as *const CxxInitializerList<i32>;
    return (*cont_).size();
}
pub unsafe fn empty_7(il_: ParameterObject<CxxInitializerList<i32>>) -> bool {
    let il_ = il_.as_ptr() as *mut CxxInitializerList<i32>;
    return ((*il_).size()) == (0_usize);
}
pub unsafe fn data_8(il_: ParameterObject<CxxInitializerList<i32>>) -> *const i32 {
    let il_ = il_.as_ptr() as *mut CxxInitializerList<i32>;
    return (*il_).begin();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_execution_sequenced_policy {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_execution_parallel_policy {
    __empty: EmptyObject,
}
pub static mut seq_9: std::cell::LazyCell<std_execution_sequenced_policy> =
    std::cell::LazyCell::new(|| unsafe { <std_execution_sequenced_policy>::default() });
pub static mut par_10: std::cell::LazyCell<std_execution_parallel_policy> =
    std::cell::LazyCell::new(|| unsafe { <std_execution_parallel_policy>::default() });
pub unsafe fn minmax_element_11(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<std_less_int_>,
) {
    let _a0 = _a0.as_ptr() as *const std_execution_parallel_policy;
    let args_1 = args_1.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_3 = args_3.as_ptr() as *mut std_less_int_;
    {
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_2,
                Constructor::construct(&raw mut __tmp_2, ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_3,
                Constructor::construct(&raw mut __tmp_3, ((args_2).bind_rvalue(),))
            );
            minmax_element_12(
                __return,
                ParameterObject::bind(&mut __tmp_2),
                ParameterObject::bind(&mut __tmp_3),
                *args_3,
            )
        }
    };
    return;
}
pub unsafe fn mismatch_13(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<RandomAccessIterator<i32>>,
    args_5: RvalueRef<std_equal_to_int_>,
) {
    let _a0 = _a0.as_ptr() as *const std_execution_sequenced_policy;
    let args_1 = args_1.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_3 = args_3.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_4 = args_4.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_5 = args_5.as_ptr() as *mut std_equal_to_int_;
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_4,
                Constructor::construct(&raw mut __tmp_4, ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_5,
                Constructor::construct(&raw mut __tmp_5, ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_6,
                Constructor::construct(&raw mut __tmp_6, ((args_3).bind_rvalue(),))
            );
            temporary!(
                __tmp_7,
                Constructor::construct(&raw mut __tmp_7, ((args_4).bind_rvalue(),))
            );
            mismatch_14(
                __return,
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
                *args_5,
            )
        }
    };
    return;
}
pub unsafe fn set_intersection_15(
    __return: *mut RandomAccessIterator<i32>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<RandomAccessIterator<i32>>,
    args_5: RvalueRef<RandomAccessIterator<i32>>,
    args_6: RvalueRef<std_less_int_>,
) {
    let _a0 = _a0.as_ptr() as *const std_execution_parallel_policy;
    let args_1 = args_1.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_2 = args_2.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_3 = args_3.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_4 = args_4.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_5 = args_5.as_ptr() as *mut RandomAccessIterator<i32>;
    let args_6 = args_6.as_ptr() as *mut std_less_int_;
    {
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_8,
                Constructor::construct(&raw mut __tmp_8, ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_9,
                Constructor::construct(&raw mut __tmp_9, ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_10,
                Constructor::construct(&raw mut __tmp_10, ((args_3).bind_rvalue(),))
            );
            temporary!(
                __tmp_11,
                Constructor::construct(&raw mut __tmp_11, ((args_4).bind_rvalue(),))
            );
            temporary!(
                __tmp_12,
                Constructor::construct(&raw mut __tmp_12, ((args_5).bind_rvalue(),))
            );
            set_intersection_16(
                __return,
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
                ParameterObject::bind(&mut __tmp_10),
                ParameterObject::bind(&mut __tmp_11),
                ParameterObject::bind(&mut __tmp_12),
                *args_6,
            )
        }
    };
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(a, CxxVector<i32>, |a| Constructor::construct(
        a,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3, 4,]) as *const i32, 4)))
                .bind_parameter_object(),
        )
    ));
    object!(b, CxxVector<i32>, |b| Constructor::construct(
        b,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 4, 4, 5,]) as *const i32, 5)))
                .bind_parameter_object(),
        )
    ));
    object!(o, CxxVector<i32>, |o| Constructor::construct(o, (8_usize,)));
    object!(
        p,
        (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
        |p| {
            temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_13 = (a).begin());
                temporary!(__tmp_14 = (a).end());
                temporary!(__tmp_15 = (b).begin());
                temporary!(__tmp_16 = (b).end());
                mismatch_14(
                    p,
                    ParameterObject::bind(&mut __tmp_13),
                    ParameterObject::bind(&mut __tmp_14),
                    ParameterObject::bind(&mut __tmp_15),
                    ParameterObject::bind(&mut __tmp_16),
                    <std_equal_to_int_>::default(),
                )
            }
        }
    );
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(
                *((Indirection::indirection((&mut (p).0).bind_lvalue_const())).as_ptr()
                    as *mut i32),
            );
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_17,) => {
                (*__tmp_17).put(
                    *((Indirection::indirection((&mut (p).1).bind_lvalue_const())).as_ptr()
                        as *mut i32),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        q,
        (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
        |q| {
            temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_22: std_equal_to_int_ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_18 = (a).begin());
                temporary!(__tmp_19 = (a).end());
                temporary!(__tmp_20 = (b).begin());
                temporary!(__tmp_21 = (b).end());
                temporary!(__tmp_22 = <std_equal_to_int_>::default());
                mismatch_13(
                    q,
                    LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut seq_9))),
                    RvalueRef::bind(&mut __tmp_18),
                    RvalueRef::bind(&mut __tmp_19),
                    RvalueRef::bind(&mut __tmp_20),
                    RvalueRef::bind(&mut __tmp_21),
                    RvalueRef::bind(&mut __tmp_22),
                )
            }
        }
    );
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(
                *((Indirection::indirection((&mut (q).0).bind_lvalue_const())).as_ptr()
                    as *mut i32),
            );
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_23,) => {
                (*__tmp_23).put(
                    *((Indirection::indirection((&mut (q).1).bind_lvalue_const())).as_ptr()
                        as *mut i32),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(e, RandomAccessIterator<i32>, |e| {
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: std_less_int_ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_24 = (a).begin());
            temporary!(__tmp_25 = (a).end());
            temporary!(__tmp_26 = (b).begin());
            temporary!(__tmp_27 = (b).end());
            temporary!(__tmp_28 = (o).begin());
            temporary!(__tmp_29 = <std_less_int_>::default());
            set_intersection_15(
                e,
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_10))),
                RvalueRef::bind(&mut __tmp_24),
                RvalueRef::bind(&mut __tmp_25),
                RvalueRef::bind(&mut __tmp_26),
                RvalueRef::bind(&mut __tmp_27),
                RvalueRef::bind(&mut __tmp_28),
                RvalueRef::bind(&mut __tmp_29),
            )
        }
    });
    {
        match (match ({
            let mut __tmp_32 = {
                (match (&mut ((o).begin()) as *const RandomAccessIterator<i32>,) {
                    (__tmp_33,) => {
                        let mut __r: isize = 0;
                        Subtraction::subtraction(
                            &raw mut __r,
                            (&mut e).bind_lvalue_const(),
                            (__tmp_33).bind_lvalue_const(),
                        );
                        __r
                    }
                }) as i64
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_32);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_31,) => {
                (*__tmp_31).put(*(o).element(0_usize));
                &raw mut (*__tmp_31)
            }
        } as *mut Stream,)
        {
            (__tmp_30,) => {
                (*__tmp_30).put(*(o).element(2_usize));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        m,
        (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
        |m| {
            temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_36: std_less_int_ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_34 = (a).begin());
                temporary!(__tmp_35 = (a).end());
                temporary!(__tmp_36 = <std_less_int_>::default());
                minmax_element_11(
                    m,
                    LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_10))),
                    RvalueRef::bind(&mut __tmp_34),
                    RvalueRef::bind(&mut __tmp_35),
                    RvalueRef::bind(&mut __tmp_36),
                )
            }
        }
    );
    {
        match ({
            (*libcc2rs::cout_unsafe()).put(
                *((Indirection::indirection((&mut (m).0).bind_lvalue_const())).as_ptr()
                    as *mut i32),
            );
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_37,) => {
                (*__tmp_37).put(
                    *((Indirection::indirection((&mut (m).1).bind_lvalue_const())).as_ptr()
                        as *mut i32),
                );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    temporary!(__tmp_38: [ i32 ; 3] = ZeroInitialization::zero_init());
    let mut il: CxxInitializerList<i32> =
        CxxInitializerList::new(temporary!(__tmp_38 = [5, 6, 7,]) as *const i32, 3);
    {
        temporary!(__tmp_45: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_48: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            match (match (match (match (match ({
                let mut __tmp_44 = { *cbegin_0(LvalueRef::bind(&il)) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_44);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_43,) => {
                    (*__tmp_43).put(
                        ((cend_2(LvalueRef::bind(&il)) as usize)
                            .wrapping_sub(
                                ({
                                    temporary!(__tmp_45 = il.clone());
                                    begin_1(ParameterObject::bind(&mut __tmp_45))
                                }) as usize,
                            )
                            .cast_signed()
                            / ::std::mem::size_of::<i32>().cast_signed())
                            as i64,
                    );
                    &raw mut (*__tmp_43)
                }
            } as *mut Stream,)
            {
                (__tmp_42,) => {
                    (*__tmp_42).put(
                        *((std_reverse_iterator_const_int_ptr_::operator_deref(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_46 = {
                                    temporary!(__tmp_47 = il.clone());
                                    rbegin_17(ParameterObject::bind(&mut __tmp_47))
                                }
                            ))),
                        )))
                        .as_ptr() as *const i32),
                    );
                    &raw mut (*__tmp_42)
                }
            } as *mut Stream,)
            {
                (__tmp_41,) => {
                    (*__tmp_41).put(size_6(LvalueRef::bind(&il)) as u64);
                    &raw mut (*__tmp_41)
                }
            } as *mut Stream,)
            {
                (__tmp_40,) => {
                    (*__tmp_40).put({
                        temporary!(__tmp_48 = il.clone());
                        empty_7(ParameterObject::bind(&mut __tmp_48))
                    });
                    &raw mut (*__tmp_40)
                }
            } as *mut Stream,)
            {
                (__tmp_39,) => {
                    (*__tmp_39).put(
                        *({
                            temporary!(__tmp_49 = il.clone());
                            data_8(ParameterObject::bind(&mut __tmp_49))
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let cil: *const CxxInitializerList<i32> = &il;
    {
        temporary!(__tmp_53: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_55: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init());
        temporary!(__tmp_54: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_52 = { *cbegin_0(LvalueRef::bind(cil)) };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_52);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_51,) => {
                    (*__tmp_51).put(
                        *((std_reverse_iterator_const_int_ptr_::operator_deref(LvalueRef::bind(
                            &(*(temporary!(__tmp_53 = crbegin_18(LvalueRef::bind(cil),)))),
                        )))
                        .as_ptr() as *const i32),
                    );
                    &raw mut (*__tmp_51)
                }
            } as *mut Stream,)
            {
                (__tmp_50,) => {
                    (*__tmp_50).put(
                        *((std_reverse_iterator_const_int_ptr_::operator_deref(LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_54 = std_reverse_iterator_const_int_ptr_::operator_sub(
                                    LvalueRef::bind(
                                        &(*(temporary!(
                                            __tmp_55 = crend_19(LvalueRef::bind(cil),)
                                        )))
                                    ),
                                    1_isize,
                                )
                            ))),
                        )))
                        .as_ptr() as *const i32),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn mismatch_14(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: std_equal_to_int_,
) {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) && ({
        let _a: *const i32 =
            &(*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32));
        let _b: *const i32 =
            &(*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32));
        std_equal_to_int_::operator_call(
            LvalueRef::bind(&raw const pred),
            LvalueRef::bind(_a),
            LvalueRef::bind(_b),
        )
    }) {
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
    }
    __return.write(((*first1).clone(), (*first2).clone()));
    return;
}
pub unsafe fn set_intersection_16(
    __return: *mut RandomAccessIterator<i32>,
    first1: ParameterObject<RandomAccessIterator<i32>>,
    last1: ParameterObject<RandomAccessIterator<i32>>,
    first2: ParameterObject<RandomAccessIterator<i32>>,
    last2: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<i32>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<i32>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<i32>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<i32>;
    let out = out.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while (NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (first2).bind_lvalue_const(),
        (last2).bind_lvalue_const(),
    )) {
        if {
            let _a: *const i32 =
                &(*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32));
            let _b: *const i32 =
                &(*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32));
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
        } else if {
            let _a: *const i32 =
                &(*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr() as *mut i32));
            let _b: *const i32 =
                &(*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32));
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        } else {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) =
                *((Indirection::indirection((first1).bind_lvalue_const())).as_ptr() as *mut i32);
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
            PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn minmax_element_12(
    __return: *mut (RandomAccessIterator<i32>, RandomAccessIterator<i32>),
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    object!(
        low,
        RandomAccessIterator<i32>,
        |low| Constructor::construct(low, ((first).bind_lvalue_const(),))
    );
    object!(high, RandomAccessIterator<i32>, |high| {
        Constructor::construct(high, ((first).bind_lvalue_const(),))
    });
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        __return.write(((low).clone(), (high).clone()));
        return;
    }
    if {
        let _a: *const i32 =
            &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32));
        let _b: *const i32 =
            &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr() as *mut i32));
        std_less_int_::operator_call(
            LvalueRef::bind(&raw const comp),
            LvalueRef::bind(_a),
            LvalueRef::bind(_b),
        )
    } {
        CopyAssignable::copy_assign((&mut low).bind_lvalue(), (first).bind_lvalue_const()).as_ptr();
    } else {
        CopyAssignable::copy_assign((&mut high).bind_lvalue(), (first).bind_lvalue_const())
            .as_ptr();
    }
    PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(next, RandomAccessIterator<i32>, |next| {
                Constructor::construct(next, ((first).bind_lvalue_const(),))
            });
            PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
            if Cpp17EqualityComparable::is_equal(
                (&mut next).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                if {
                    let _a: *const i32 = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                } else if !({
                    let _a: *const i32 = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                break 'loop_;
            }
            if {
                let _a: *const i32 = &(*((Indirection::indirection((&mut next).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                let _b: *const i32 = &(*((Indirection::indirection((first).bind_lvalue_const()))
                    .as_ptr() as *mut i32));
                std_less_int_::operator_call(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            } {
                if {
                    let _a: *const i32 =
                        &(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !({
                    let _a: *const i32 = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            } else {
                if {
                    let _a: *const i32 = &(*((Indirection::indirection((first).bind_lvalue_const()))
                        .as_ptr() as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut low).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (&mut low).bind_lvalue(),
                        (first).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                if !({
                    let _a: *const i32 =
                        &(*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _b: *const i32 =
                        &(*((Indirection::indirection((&mut high).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    std_less_int_::operator_call(
                        LvalueRef::bind(&raw const comp),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (&mut high).bind_lvalue(),
                        (&mut next).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(((low).clone(), (high).clone()));
    return;
}
pub unsafe fn rbegin_17(
    list: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    return {
        let mut __v: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_const_int_ptr_::constructor_2(&raw mut __v, (*list).end());
        __v
    };
}
pub unsafe fn crbegin_18(
    c: LvalueRef<Const<CxxInitializerList<i32>>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let c = c.as_ptr() as *const CxxInitializerList<i32>;
    {
        temporary!(__tmp_56: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_56 = (*c).clone());
            rbegin_17(ParameterObject::bind(&mut __tmp_56))
        };
    };
}
pub unsafe fn begin_1(list: ParameterObject<CxxInitializerList<i32>>) -> *const i32 {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    return (*list).begin();
}
pub unsafe fn end_3(list: ParameterObject<CxxInitializerList<i32>>) -> *const i32 {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    return (*list).end();
}
pub unsafe fn rend_20(
    list: ParameterObject<CxxInitializerList<i32>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let list = list.as_ptr() as *mut CxxInitializerList<i32>;
    return {
        let mut __v: std_reverse_iterator_const_int_ptr_ = ZeroInitialization::zero_init();
        std_reverse_iterator_const_int_ptr_::constructor_2(&raw mut __v, (*list).begin());
        __v
    };
}
pub unsafe fn crend_19(
    c: LvalueRef<Const<CxxInitializerList<i32>>>,
) -> std_reverse_iterator_const_int_ptr_ {
    let c = c.as_ptr() as *const CxxInitializerList<i32>;
    {
        temporary!(__tmp_57: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(__tmp_57 = (*c).clone());
            rend_20(ParameterObject::bind(&mut __tmp_57))
        };
    };
}
pub unsafe fn allocator_allocate_21(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_22(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_24(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_26(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const seq_9);
    std::cell::LazyCell::force(&*&raw const par_10);
}
