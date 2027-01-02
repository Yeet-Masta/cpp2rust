#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn test_1(c: ParameterObject<CxxVector<i32>>) {
    let c = c.as_ptr() as *mut CxxVector<i32>;
    object!(i, RandomAccessIterator<i32>, |i| Addition::addition(
        i,
        (&mut ((*c).begin())).bind_lvalue_const(),
        (&(1_isize)).bind_lvalue_const()
    ));
    object!(j, RandomAccessIterator<i32>, |j| Addition::addition(
        j,
        (&mut ((*c).begin())).bind_lvalue_const(),
        (&(2_isize)).bind_lvalue_const()
    ));
    {
        match (match (match (match (match (match (match (match (match ({
            let mut __tmp_9 = {
                Cpp17EqualityComparable::is_equal(
                    (&mut i).bind_lvalue_const(),
                    (&mut j).bind_lvalue_const(),
                )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_9);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_8,) => {
                (*__tmp_8).put(Cpp17EqualityComparable::is_equal(
                    (&mut j).bind_lvalue_const(),
                    (&mut i).bind_lvalue_const(),
                ));
                &raw mut (*__tmp_8)
            }
        } as *mut Stream,)
        {
            (__tmp_7,) => {
                (*__tmp_7).put(__normal_iterator_operator_ExclaimEqual_2(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_7)
            }
        } as *mut Stream,)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(__normal_iterator_operator_Less_3(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_6)
            }
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(__normal_iterator_operator_Less_4(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_5)
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(__normal_iterator_operator_Greater_5(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_4)
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(__normal_iterator_operator_LessEqual_6(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_3)
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(__normal_iterator_operator_GreaterEqual_7(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_2)
            }
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put(__normal_iterator_operator_Minus_8(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_1)
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(__normal_iterator_operator_Minus_9(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ) as i64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
}
pub unsafe fn test_10(c: ParameterObject<Vec<libc::c_char>>) {
    let c = c.as_ptr() as *mut Vec<libc::c_char>;
    object!(i, RandomAccessIterator<libc::c_char>, |i| {
        Addition::addition(
            i,
            (&mut (RandomAccessIterator::Vec((*c).as_mut_ptr()))).bind_lvalue_const(),
            (&(1_isize)).bind_lvalue_const(),
        )
    });
    object!(j, RandomAccessIterator<libc::c_char>, |j| {
        Addition::addition(
            j,
            (&mut (RandomAccessIterator::Vec((*c).as_ptr().cast_mut()))).bind_lvalue_const(),
            (&(2_isize)).bind_lvalue_const(),
        )
    });
    {
        match (match (match (match (match (match (match (match (match ({
            let mut __tmp_19 = {
                Cpp17EqualityComparable::is_equal(
                    (&mut i).bind_lvalue_const(),
                    (&mut j).bind_lvalue_const(),
                )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_19);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_18,) => {
                (*__tmp_18).put(Cpp17EqualityComparable::is_equal(
                    (&mut j).bind_lvalue_const(),
                    (&mut i).bind_lvalue_const(),
                ));
                &raw mut (*__tmp_18)
            }
        } as *mut Stream,)
        {
            (__tmp_17,) => {
                (*__tmp_17).put(__normal_iterator_operator_ExclaimEqual_11(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_17)
            }
        } as *mut Stream,)
        {
            (__tmp_16,) => {
                (*__tmp_16).put(__normal_iterator_operator_Less_12(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_16)
            }
        } as *mut Stream,)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(__normal_iterator_operator_Less_13(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_15)
            }
        } as *mut Stream,)
        {
            (__tmp_14,) => {
                (*__tmp_14).put(__normal_iterator_operator_Greater_14(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_14)
            }
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(__normal_iterator_operator_LessEqual_15(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_13)
            }
        } as *mut Stream,)
        {
            (__tmp_12,) => {
                (*__tmp_12).put(__normal_iterator_operator_GreaterEqual_16(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_12)
            }
        } as *mut Stream,)
        {
            (__tmp_11,) => {
                (*__tmp_11).put(__normal_iterator_operator_Minus_17(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_11)
            }
        } as *mut Stream,)
        {
            (__tmp_10,) => {
                (*__tmp_10).put(__normal_iterator_operator_Minus_18(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ) as i64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
}
pub unsafe fn test_19(c: ParameterObject<CxxVector<Vec<libc::c_char>>>) {
    let c = c.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    object!(i, RandomAccessIterator<Vec<libc::c_char>>, |i| {
        Addition::addition(
            i,
            (&mut ((*c).begin())).bind_lvalue_const(),
            (&(1_isize)).bind_lvalue_const(),
        )
    });
    object!(j, RandomAccessIterator<Vec<libc::c_char>>, |j| {
        Addition::addition(
            j,
            (&mut ((*c).begin())).bind_lvalue_const(),
            (&(2_isize)).bind_lvalue_const(),
        )
    });
    {
        match (match (match (match (match (match (match (match (match ({
            let mut __tmp_29 = {
                Cpp17EqualityComparable::is_equal(
                    (&mut i).bind_lvalue_const(),
                    (&mut j).bind_lvalue_const(),
                )
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_29);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_28,) => {
                (*__tmp_28).put(Cpp17EqualityComparable::is_equal(
                    (&mut j).bind_lvalue_const(),
                    (&mut i).bind_lvalue_const(),
                ));
                &raw mut (*__tmp_28)
            }
        } as *mut Stream,)
        {
            (__tmp_27,) => {
                (*__tmp_27).put(__normal_iterator_operator_ExclaimEqual_20(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_27)
            }
        } as *mut Stream,)
        {
            (__tmp_26,) => {
                (*__tmp_26).put(__normal_iterator_operator_Less_21(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_26)
            }
        } as *mut Stream,)
        {
            (__tmp_25,) => {
                (*__tmp_25).put(__normal_iterator_operator_Less_22(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_25)
            }
        } as *mut Stream,)
        {
            (__tmp_24,) => {
                (*__tmp_24).put(__normal_iterator_operator_Greater_23(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_24)
            }
        } as *mut Stream,)
        {
            (__tmp_23,) => {
                (*__tmp_23).put(__normal_iterator_operator_LessEqual_24(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_23)
            }
        } as *mut Stream,)
        {
            (__tmp_22,) => {
                (*__tmp_22).put(__normal_iterator_operator_GreaterEqual_25(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_22)
            }
        } as *mut Stream,)
        {
            (__tmp_21,) => {
                (*__tmp_21).put(__normal_iterator_operator_Minus_26(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_21)
            }
        } as *mut Stream,)
        {
            (__tmp_20,) => {
                (*__tmp_20).put(__normal_iterator_operator_Minus_27(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ) as i64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_30: CxxVector<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_30,
                Constructor::construct(
                    &raw mut __tmp_30,
                    (
                        (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                            .bind_parameter_object(),
                    )
                )
            );
            test_1(ParameterObject::bind(&mut __tmp_30))
        }
    };
    {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_31 = std::slice::from_raw_parts(
                    c"abc".as_ptr(),
                    (0..)
                        .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                        .count()
                        + 1
                )
                .to_vec()
            );
            test_10(ParameterObject::bind(&mut __tmp_31))
        }
    };
    {
        temporary!(__tmp_33: [ Vec<libc::c_char> ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_32: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_32,
                Constructor::construct(
                    &raw mut __tmp_32,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_33 = [
                                std::slice::from_raw_parts(
                                    c"a".as_ptr(),
                                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"b".as_ptr(),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                                std::slice::from_raw_parts(
                                    c"c".as_ptr(),
                                    (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec(),
                            ]
                        ) as *const Vec<libc::c_char>,
                        3
                    )))
                        .bind_parameter_object(),)
                )
            );
            test_19(ParameterObject::bind(&mut __tmp_32))
        }
    };
    0
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_2(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_11(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_20(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_Less_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_9(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_4(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_8(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_12(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_18(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_13(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_17(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_21(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_27(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_22(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_26(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_9(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_14(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_18(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_23(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_27(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_6(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_9(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_15(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_18(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_24(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_27(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_7(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_8(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_16(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_17(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_25(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_26(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_Minus_8(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_36,
                Constructor::construct(&raw mut __tmp_36, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_35,
                Constructor::construct(&raw mut __tmp_35, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_34,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_36).bind_lvalue_const(),
                        (__tmp_34).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_9(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_39,
                Constructor::construct(&raw mut __tmp_39, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_38,
                Constructor::construct(&raw mut __tmp_38, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_37,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_37).bind_lvalue_const(),
                        (&mut __tmp_39).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_17(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return {
        temporary!(__tmp_41: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_42,
                Constructor::construct(&raw mut __tmp_42, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_41,
                Constructor::construct(&raw mut __tmp_41, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<libc::c_char>,)
            {
                (__tmp_40,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_42).bind_lvalue_const(),
                        (__tmp_40).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_18(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return {
        temporary!(__tmp_44: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_44,
                Constructor::construct(&raw mut __tmp_44, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<libc::c_char>,)
            {
                (__tmp_43,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_43).bind_lvalue_const(),
                        (&mut __tmp_45).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_26(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return {
        temporary!(__tmp_47: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_48: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_48,
                Constructor::construct(&raw mut __tmp_48, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_47,
                Constructor::construct(&raw mut __tmp_47, ((b).bind_lvalue_const(),))
            )
                as *const RandomAccessIterator<Vec<libc::c_char>>,)
            {
                (__tmp_46,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_48).bind_lvalue_const(),
                        (__tmp_46).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_27(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return {
        temporary!(__tmp_50: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_51,
                Constructor::construct(&raw mut __tmp_51, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_50,
                Constructor::construct(&raw mut __tmp_50, ((a).bind_lvalue_const(),))
            )
                as *const RandomAccessIterator<Vec<libc::c_char>>,)
            {
                (__tmp_49,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_49).bind_lvalue_const(),
                        (&mut __tmp_51).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
