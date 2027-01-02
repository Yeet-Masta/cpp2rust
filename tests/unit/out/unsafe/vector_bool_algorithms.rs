#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn algorithms_0() {
    object!(v, CxxVector<bool>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([true, false, true, true,]) as *const bool, 4)))
                .bind_parameter_object(),
        )
    ));
    object!(w, CxxVector<bool>, |w| Constructor::construct(
        w,
        (4_usize,)
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<bool> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_0 = (v).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_1 = (v).end()))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_2 = (w).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct(&raw mut __v, (__out.bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_5: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %td\n".as_ptr() as *const libc::c_char,
            (Cpp17EqualityComparable::is_equal(
                (&mut v).bind_lvalue_const(),
                (&mut w).bind_lvalue_const(),
            )) as i32,
            {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (temporary!(
                        __tmp_3,
                        match (temporary!(__tmp_5 = false) as *const bool,) {
                            (__tmp_4,) => {
                                {
                                    let __it = (temporary!(__tmp_6 = (v).begin()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    let __last = (temporary!(__tmp_7 = (v).end()))
                                        .bind_parameter_object()
                                        .as_ptr();
                                    while NotEqualComparable::is_not_equal(
                                        __it.bind_lvalue_const(),
                                        __last.bind_lvalue_const(),
                                    ) && !Cpp17EqualityComparable::is_equal(
                                        Indirection::indirection(__it.bind_lvalue_const()),
                                        (&(*__tmp_4)).bind_lvalue_const(),
                                    ) {
                                        PrefixIncrement::prefix_increment(__it.bind_lvalue());
                                    }
                                    Constructor::construct(&raw mut __tmp_3, (__it.bind_rvalue(),));
                                }
                            }
                        }
                    ))
                    .bind_lvalue_const(),
                    (temporary!(__tmp_8 = (v).begin())).bind_lvalue_const(),
                );
                __r
            },
        )
    };
    {
        temporary!(__tmp_9: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<bool> = ZeroInitialization::zero_init();
            {
                temporary!(__tmp_9 = (v).begin());
                temporary!(
                    __tmp_10,
                    Addition::addition(
                        &raw mut __tmp_10,
                        (temporary!(__tmp_11 = (v).begin())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_12 = (w).end());
                copy_backward_1(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                    ParameterObject::bind(&mut __tmp_12),
                )
            };
        }
    };
    libc::printf(
        c"%d%d%d%d\n".as_ptr() as *const libc::c_char,
        (*((w).element(0_usize))) as i32,
        (*((w).element(1_usize))) as i32,
        (*((w).element(2_usize))) as i32,
        (*((w).element(3_usize))) as i32,
    );
    object!(f, CxxVector<bool>, |f| Constructor::construct(
        f,
        (
            (&mut (CxxInitializerList::new(&mut ([false,]) as *const bool, 1)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_14: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        libc::printf(c"%td\n".as_ptr() as *const libc::c_char, {
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (temporary!(__tmp_13, {
                    temporary!(__tmp_14 = (v).begin());
                    temporary!(__tmp_15 = (v).end());
                    temporary!(__tmp_16 = (f).begin());
                    temporary!(__tmp_17 = (f).end());
                    find_first_of_2(
                        &raw mut __tmp_13,
                        ParameterObject::bind(&mut __tmp_14),
                        ParameterObject::bind(&mut __tmp_15),
                        ParameterObject::bind(&mut __tmp_16),
                        ParameterObject::bind(&mut __tmp_17),
                    )
                }))
                .bind_lvalue_const(),
                (temporary!(__tmp_18 = (v).begin())).bind_lvalue_const(),
            );
            __r
        })
    };
    vector_flip_3(LvalueRef::bind(&mut w));
    {
        temporary!(__tmp_20: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        match (temporary!(__tmp_20 = true) as *const bool,) {
            (__tmp_19,) => {
                let __it = (temporary!(__tmp_21 = (w).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_22 = (w).end()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__it.bind_lvalue_const()),
                        (&(*__tmp_19)).bind_lvalue_const(),
                    );
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    };
    {
        temporary!(__tmp_23: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_25: bool = ZeroInitialization::zero_init());
        libc::printf(c"%td\n".as_ptr() as *const libc::c_char, {
            temporary!(__tmp_23 = (w).begin());
            temporary!(__tmp_24 = (w).end());
            temporary!(__tmp_25 = true);
            count_4(
                ParameterObject::bind(&mut __tmp_23),
                ParameterObject::bind(&mut __tmp_24),
                LvalueRef::bind(&mut __tmp_25),
            )
        })
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    algorithms_0();
    0
}
pub unsafe fn find_first_of_2(
    __return: *mut RandomAccessIterator<bool>,
    first1: ParameterObject<RandomAccessIterator<bool>>,
    last1: ParameterObject<RandomAccessIterator<bool>>,
    first2: ParameterObject<RandomAccessIterator<bool>>,
    last2: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first1 = first1.as_ptr() as *mut RandomAccessIterator<bool>;
    let last1 = last1.as_ptr() as *mut RandomAccessIterator<bool>;
    let first2 = first2.as_ptr() as *mut RandomAccessIterator<bool>;
    let last2 = last2.as_ptr() as *mut RandomAccessIterator<bool>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                object!(it, RandomAccessIterator<bool>, |it| Constructor::construct(
                    it,
                    ((first2).bind_lvalue_const(),)
                ));
                'loop_: while NotEqualComparable::is_not_equal(
                    (&mut it).bind_lvalue_const(),
                    (last2).bind_lvalue_const(),
                ) {
                    'for_body: {
                        if {
                            temporary!(__tmp_26: *mut bool = ZeroInitialization::zero_init());
                            temporary!(__tmp_27: *mut bool = ZeroInitialization::zero_init());
                            {
                                let _self_: *const *mut bool = temporary!(
                                    __tmp_26 =
                                        Indirection::indirection((first1).bind_lvalue_const())
                                            .as_ptr()
                                );
                                temporary!(
                                    __tmp_27 =
                                        Indirection::indirection((&mut it).bind_lvalue_const())
                                            .as_ptr()
                                );
                                _Bit_reference_operator_EqualEqual_5(
                                    LvalueRef::bind(_self_),
                                    LvalueRef::bind(&mut __tmp_27),
                                )
                            }
                        } {
                            Constructor::construct(__return, ((first1).bind_rvalue(),));
                            return;
                        }
                    }
                    PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr();
                }
            }
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last1).bind_rvalue(),));
    return;
}
pub unsafe fn count_4(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
    value: LvalueRef<Const<bool>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let last = last.as_ptr() as *mut RandomAccessIterator<bool>;
    let value = value.as_ptr() as *const bool;
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((*(Indirection::indirection((first).bind_lvalue_const()).as_ptr())) as i32)
                == ((*value) as i32)
            {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn copy_backward_1(
    __return: *mut RandomAccessIterator<bool>,
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
    out: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<bool>;
    let last = last.as_ptr() as *mut RandomAccessIterator<bool>;
    let out = out.as_ptr() as *mut RandomAccessIterator<bool>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        {
            temporary!(__tmp_29: *mut bool = ZeroInitialization::zero_init());
            temporary!(__tmp_31: *mut bool = ZeroInitialization::zero_init());
            match (
                temporary!(
                    __tmp_29 = Indirection::indirection(
                        (PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr())
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *const *mut bool,
                temporary!(
                    __tmp_31 = Indirection::indirection(
                        (PrefixDecrement::prefix_decrement((out).bind_lvalue()).as_ptr())
                            .bind_lvalue_const()
                    )
                    .as_ptr()
                ) as *mut *mut bool,
            ) {
                (__tmp_28, __tmp_30) => {
                    *(*__tmp_30) = *(*__tmp_28);
                    *__tmp_30
                }
            }
        };
    }
    Constructor::construct(__return, ((out).bind_rvalue(),));
    return;
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_9(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(false);
        __p
    };
}
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn vector_flip_3(self_: LvalueRef<CxxVector<bool>>) {
    let self_ = self_.as_ptr() as *mut CxxVector<bool>;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*self_).size()) {
            'for_body: {
                {
                    temporary!(__tmp_34: *mut bool = ZeroInitialization::zero_init());
                    match (
                        { !(*((*self_).element(i))) },
                        temporary!(__tmp_34 = (*self_).element(i)) as *mut *mut bool,
                    ) {
                        (mut __tmp_32, __tmp_33) => {
                            *(*__tmp_33) = __tmp_32;
                            *__tmp_33
                        }
                    }
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _Bit_reference_operator_EqualEqual_5(
    self_: LvalueRef<Const<*mut bool>>,
    other: LvalueRef<Const<*mut bool>>,
) -> bool {
    let self_ = self_.as_ptr() as *const *mut bool;
    let other = other.as_ptr() as *const *mut bool;
    return ((*(*self_)) as i32) == ((*(*other)) as i32);
}
pub unsafe fn __cpp2rust_init_globals() {}
