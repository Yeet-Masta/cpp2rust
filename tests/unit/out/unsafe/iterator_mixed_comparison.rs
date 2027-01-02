#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn test_0(c: ParameterObject<CxxVector<i32>>) {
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
                (*__tmp_7).put(__normal_iterator_operator_ExclaimEqual_1(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_7)
            }
        } as *mut Stream,)
        {
            (__tmp_6,) => {
                (*__tmp_6).put(__normal_iterator_operator_Less_2(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_6)
            }
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(__normal_iterator_operator_Less_3(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_5)
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put(__normal_iterator_operator_Greater_4(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_4)
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put(__normal_iterator_operator_LessEqual_5(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_3)
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(__normal_iterator_operator_GreaterEqual_6(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_2)
            }
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put(__normal_iterator_operator_Minus_7(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_1)
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(__normal_iterator_operator_Minus_8(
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
pub unsafe fn test_9(c: ParameterObject<Vec<libc::c_char>>) {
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
                (*__tmp_17).put(__normal_iterator_operator_ExclaimEqual_10(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_17)
            }
        } as *mut Stream,)
        {
            (__tmp_16,) => {
                (*__tmp_16).put(__normal_iterator_operator_Less_11(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_16)
            }
        } as *mut Stream,)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(__normal_iterator_operator_Less_12(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_15)
            }
        } as *mut Stream,)
        {
            (__tmp_14,) => {
                (*__tmp_14).put(__normal_iterator_operator_Greater_13(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_14)
            }
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(__normal_iterator_operator_LessEqual_14(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_13)
            }
        } as *mut Stream,)
        {
            (__tmp_12,) => {
                (*__tmp_12).put(__normal_iterator_operator_GreaterEqual_15(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_12)
            }
        } as *mut Stream,)
        {
            (__tmp_11,) => {
                (*__tmp_11).put(__normal_iterator_operator_Minus_16(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_11)
            }
        } as *mut Stream,)
        {
            (__tmp_10,) => {
                (*__tmp_10).put(__normal_iterator_operator_Minus_17(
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
pub unsafe fn test_18(c: ParameterObject<CxxVector<Vec<libc::c_char>>>) {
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
                (*__tmp_27).put(__normal_iterator_operator_ExclaimEqual_19(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_27)
            }
        } as *mut Stream,)
        {
            (__tmp_26,) => {
                (*__tmp_26).put(__normal_iterator_operator_Less_20(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_26)
            }
        } as *mut Stream,)
        {
            (__tmp_25,) => {
                (*__tmp_25).put(__normal_iterator_operator_Less_21(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_25)
            }
        } as *mut Stream,)
        {
            (__tmp_24,) => {
                (*__tmp_24).put(__normal_iterator_operator_Greater_22(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_24)
            }
        } as *mut Stream,)
        {
            (__tmp_23,) => {
                (*__tmp_23).put(__normal_iterator_operator_LessEqual_23(
                    LvalueRef::bind(&i),
                    LvalueRef::bind(&j),
                ));
                &raw mut (*__tmp_23)
            }
        } as *mut Stream,)
        {
            (__tmp_22,) => {
                (*__tmp_22).put(__normal_iterator_operator_GreaterEqual_24(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ));
                &raw mut (*__tmp_22)
            }
        } as *mut Stream,)
        {
            (__tmp_21,) => {
                (*__tmp_21).put(__normal_iterator_operator_Minus_25(
                    LvalueRef::bind(&j),
                    LvalueRef::bind(&i),
                ) as i64);
                &raw mut (*__tmp_21)
            }
        } as *mut Stream,)
        {
            (__tmp_20,) => {
                (*__tmp_20).put(__normal_iterator_operator_Minus_26(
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
            test_0(ParameterObject::bind(&mut __tmp_30))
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
            test_9(ParameterObject::bind(&mut __tmp_31))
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
            test_18(ParameterObject::bind(&mut __tmp_32))
        }
    };
    0
}
pub unsafe fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_30(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_31(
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
pub unsafe fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_33(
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
pub unsafe fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_destroy_35(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_36(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_1(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_10(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_ExclaimEqual_19(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return !(Cpp17EqualityComparable::is_equal((a).bind_lvalue_const(), (b).bind_lvalue_const()));
}
pub unsafe fn __normal_iterator_operator_Less_2(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_8(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_7(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_11(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_17(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_12(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_16(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_20(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_26(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Less_21(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_25(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_4(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_8(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_13(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_17(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_Greater_22(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_26(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        > (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_8(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_14(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_17(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_LessEqual_23(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_26(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        <= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_6(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_7(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_15(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *const RandomAccessIterator<libc::c_char>;
    return (__normal_iterator_operator_Minus_16(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_GreaterEqual_24(
    a: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const RandomAccessIterator<Vec<libc::c_char>>;
    return (__normal_iterator_operator_Minus_25(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        >= (0_i64);
}
pub unsafe fn __normal_iterator_operator_Minus_7(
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
pub unsafe fn __normal_iterator_operator_Minus_8(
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
pub unsafe fn __normal_iterator_operator_Minus_16(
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
pub unsafe fn __normal_iterator_operator_Minus_17(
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
pub unsafe fn __normal_iterator_operator_Minus_25(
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
pub unsafe fn __normal_iterator_operator_Minus_26(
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
pub unsafe fn __cpp2rust_init_globals() {}
