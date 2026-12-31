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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_greater_void_ {
    __empty: u8,
}
impl std_greater_void_ {
    pub unsafe fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) > (*b));
    }
    pub unsafe fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_void_);
        let a = (a.as_ptr() as *mut i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
    pub unsafe fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_void_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *mut i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_execution_sequenced_policy {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_execution_parallel_policy {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_execution_parallel_unsequenced_policy {
    __empty: u8,
}
pub static mut seq_0: std::cell::LazyCell<std_execution_sequenced_policy> =
    std::cell::LazyCell::new(|| unsafe { <std_execution_sequenced_policy>::default() });
pub static mut par_1: std::cell::LazyCell<std_execution_parallel_policy> =
    std::cell::LazyCell::new(|| unsafe { <std_execution_parallel_policy>::default() });
pub static mut par_unseq_2: std::cell::LazyCell<std_execution_parallel_unsequenced_policy> =
    std::cell::LazyCell::new(|| unsafe { <std_execution_parallel_unsequenced_policy>::default() });
pub static mut is_execution_policy_v_3: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut is_execution_policy_v_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn any_of_7(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> bool {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_0,
                Constructor::construct((&raw mut __tmp_0), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_1,
                Constructor::construct((&raw mut __tmp_1), ((args_2).bind_rvalue(),))
            );
            any_of_8(
                ParameterObject::bind(&mut __tmp_0),
                ParameterObject::bind(&mut __tmp_1),
                (*args_3).move_from(),
            )
        });
    };
}
pub unsafe fn copy_9(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_3: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_2: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_2,
                Constructor::construct((&raw mut __tmp_2), ((args_1).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_3,
                Constructor::construct((&raw mut __tmp_3), ((args_2).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __out = (temporary!(
                __tmp_4,
                Constructor::construct((&raw mut __tmp_4), ((args_3).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            while NotEqualComparable::is_not_equal(
                __first.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <Vec<libc::c_char> as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__out.bind_lvalue_const()),
                    Indirection::indirection(__first.bind_lvalue_const()),
                );
                PrefixIncrement::prefix_increment(__first.bind_lvalue());
                PrefixIncrement::prefix_increment(__out.bind_lvalue());
            }
            Constructor::construct((__return), (__out.bind_rvalue(),));
        }
    };
    return;
}
pub unsafe fn count_if_10(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> isize {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut FnPtr<fn(i32) -> bool>);
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_5,
                Constructor::construct((&raw mut __tmp_5), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_6,
                Constructor::construct((&raw mut __tmp_6), ((args_2).bind_rvalue(),))
            );
            count_if_11(
                ParameterObject::bind(&mut __tmp_5),
                ParameterObject::bind(&mut __tmp_6),
                (*args_3).move_from(),
            )
        });
    };
}
pub unsafe fn equal_12(
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_3: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let _a0 = (_a0.as_ptr() as *const std_execution_sequenced_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_7,
                Constructor::construct((&raw mut __tmp_7), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_8,
                Constructor::construct((&raw mut __tmp_8), ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_9,
                Constructor::construct((&raw mut __tmp_9), ((args_3).bind_rvalue(),))
            );
            equal_13(
                ParameterObject::bind(&mut __tmp_7),
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
            )
        });
    };
}
pub unsafe fn fill_14(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<i32>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(
                __tmp_10,
                Constructor::construct((&raw mut __tmp_10), ((args_1).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_11,
                Constructor::construct((&raw mut __tmp_11), ((args_2).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*args_3)).bind_lvalue_const(),
                );
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
        };
        return;
    };
}
pub unsafe fn find_15(
    __return: *mut RandomAccessIterator<i32>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: LvalueRef<i32>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut i32);
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(
                __tmp_12,
                Constructor::construct((&raw mut __tmp_12), ((args_1).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_13,
                Constructor::construct((&raw mut __tmp_13), ((args_2).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            while NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.bind_lvalue_const()),
                (&(*args_3)).bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
            }
            Constructor::construct((__return), (__it.bind_rvalue(),));
        }
    };
    return;
}
pub unsafe fn max_element_16(
    __return: *mut RandomAccessIterator<i32>,
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_sequenced_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(
                __tmp_14,
                Constructor::construct((&raw mut __tmp_14), ((args_1).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_15,
                Constructor::construct((&raw mut __tmp_15), ((args_2).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            Constructor::construct((__return), (__it.bind_lvalue_const(),));
            if NotEqualComparable::is_not_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection((__return).bind_lvalue_const()),
                        Indirection::indirection(__it.bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign(
                            (__return).bind_lvalue(),
                            __it.bind_lvalue_const(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
            }
        }
    };
    return;
}
pub unsafe fn sort_17(
    _a0: LvalueRef<Const<std_execution_parallel_unsequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<std_greater_void_>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_unsequenced_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut std_greater_void_);
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_16,
                Constructor::construct((&raw mut __tmp_16), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_17,
                Constructor::construct((&raw mut __tmp_17), ((args_2).bind_rvalue(),))
            );
            sort_18(
                ParameterObject::bind(&mut __tmp_16),
                ParameterObject::bind(&mut __tmp_17),
                (*args_3),
            )
        });
        return;
    };
}
pub unsafe fn stable_sort_19(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_18: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_18,
                Constructor::construct((&raw mut __tmp_18), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_19,
                Constructor::construct((&raw mut __tmp_19), ((args_2).bind_rvalue(),))
            );
            stable_sort_20(
                ParameterObject::bind(&mut __tmp_18),
                ParameterObject::bind(&mut __tmp_19),
            )
        });
        return;
    };
}
pub unsafe fn transform_21(
    __return: *mut RandomAccessIterator<i32>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<FnPtr<fn(i32) -> i32>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_4 = (args_4.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_20,
                Constructor::construct((&raw mut __tmp_20), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_21,
                Constructor::construct((&raw mut __tmp_21), ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_22,
                Constructor::construct((&raw mut __tmp_22), ((args_3).bind_rvalue(),))
            );
            transform_22(
                __return,
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
                ParameterObject::bind(&mut __tmp_22),
                (*args_4).move_from(),
            )
        })
    };
    return;
}
pub unsafe fn unique_23(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_23: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let __it = (temporary!(
                __tmp_23,
                Constructor::construct((&raw mut __tmp_23), ((args_1).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_24,
                Constructor::construct((&raw mut __tmp_24), ((args_2).bind_rvalue(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            if Cpp17EqualityComparable::is_equal(
                __it.bind_lvalue_const(),
                __last.bind_lvalue_const(),
            ) {
                Constructor::construct((__return), (__last.bind_rvalue(),));
            } else {
                Constructor::construct((__return), (__it.bind_lvalue_const(),));
                PrefixIncrement::prefix_increment(__it.bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    if !Cpp17EqualityComparable::is_equal(
                        Indirection::indirection((__return).bind_lvalue_const()),
                        Indirection::indirection(__it.bind_lvalue_const()),
                    ) {
                        PrefixIncrement::prefix_increment((__return).bind_lvalue());
                        <Vec<libc::c_char> as AssignableFrom<_>>::assign_from(
                            Indirection::indirection((__return).bind_lvalue_const()),
                            Indirection::indirection(__it.bind_lvalue_const()),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                PrefixIncrement::prefix_increment((__return).bind_lvalue());
            }
        }
    };
    return;
}
pub unsafe fn inclusive_scan_24(
    __return: *mut RandomAccessIterator<i32>,
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
) {
    let _a0 = (_a0.as_ptr() as *const std_execution_sequenced_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_25,
                Constructor::construct((&raw mut __tmp_25), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_26,
                Constructor::construct((&raw mut __tmp_26), ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_27,
                Constructor::construct((&raw mut __tmp_27), ((args_3).bind_rvalue(),))
            );
            inclusive_scan_25(
                __return,
                ParameterObject::bind(&mut __tmp_25),
                ParameterObject::bind(&mut __tmp_26),
                ParameterObject::bind(&mut __tmp_27),
            )
        })
    };
    return;
}
pub unsafe fn reduce_26(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
) -> i32 {
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_28,
                Constructor::construct((&raw mut __tmp_28), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_29,
                Constructor::construct((&raw mut __tmp_29), ((args_2).bind_rvalue(),))
            );
            reduce_27(
                ParameterObject::bind(&mut __tmp_28),
                ParameterObject::bind(&mut __tmp_29),
            )
        });
    };
}
pub unsafe fn transform_reduce_28(
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<i32>,
) -> i32 {
    let _a0 = (_a0.as_ptr() as *const std_execution_sequenced_policy);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_3 = (args_3.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_4 = (args_4.as_ptr() as *mut i32);
    {
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return ({
            temporary!(
                __tmp_30,
                Constructor::construct((&raw mut __tmp_30), ((args_1).bind_rvalue(),))
            );
            temporary!(
                __tmp_31,
                Constructor::construct((&raw mut __tmp_31), ((args_2).bind_rvalue(),))
            );
            temporary!(
                __tmp_32,
                Constructor::construct((&raw mut __tmp_32), ((args_3).bind_rvalue(),))
            );
            transform_reduce_29(
                ParameterObject::bind(&mut __tmp_30),
                ParameterObject::bind(&mut __tmp_31),
                ParameterObject::bind(&mut __tmp_32),
                (*args_4),
            )
        });
    };
}
pub unsafe fn for_each_30(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut f: FnPtr<fn(LvalueRef<i32>)>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let _a0 = (_a0.as_ptr() as *const std_execution_parallel_policy);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            f.call(LvalueRef::bind(
                &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)),
            ));
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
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
        ((10_usize),)
    ));
    {
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_33 = (v).begin());
            temporary!(__tmp_34 = (v).end());
            iota_31(
                ParameterObject::bind(&mut __tmp_33),
                ParameterObject::bind(&mut __tmp_34),
                -4_i32,
            )
        })
    };
    {
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_35 = (v).begin());
            temporary!(__tmp_36 = (v).end());
            for_each_30(
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1))),
                ParameterObject::bind(&mut __tmp_35),
                ParameterObject::bind(&mut __tmp_36),
                FnPtr::<fn(LvalueRef<i32>)>::new(|x: LvalueRef<i32>| unsafe {
                    let x = (x.as_ptr() as *mut i32);
                    (*x) = (((*x) * (7)) % (11));
                }),
            )
        })
    };
    {
        temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_39: std_greater_void_ = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_37 = (v).begin());
            temporary!(__tmp_38 = (v).end());
            temporary!(__tmp_39 = <std_greater_void_>::default());
            sort_17(
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_unseq_2))),
                RvalueRef::bind(&mut __tmp_37),
                RvalueRef::bind(&mut __tmp_38),
                RvalueRef::bind(&mut __tmp_39),
            )
        })
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    object!(w, (CxxVector<i32>), |w| Constructor::construct(
        (w),
        (((v).size()),)
    ));
    object!(end, (RandomAccessIterator<i32>), |end| {
        temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_40 = (v).begin());
            temporary!(__tmp_41 = (v).end());
            temporary!(__tmp_42 = (w).begin());
            temporary!(
                __tmp_43 = FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return ((x) * (x));
                    }
                })
            );
            transform_21(
                end,
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1))),
                RvalueRef::bind(&mut __tmp_40),
                RvalueRef::bind(&mut __tmp_41),
                RvalueRef::bind(&mut __tmp_42),
                RvalueRef::bind(&mut __tmp_43),
            )
        })
    });
    {
        temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_53: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_56: FnPtr<fn(i32 ,) -> bool > = ZeroInitialization::zero_init());
        {
            match (({
                match (({
                    match (({
                        let mut __tmp_47 = {
                            (Cpp17EqualityComparable::is_equal(
                                (&mut end).bind_lvalue_const(),
                                (&mut ((w).end())).bind_lvalue_const(),
                            ))
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((__tmp_47));
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_46,) => {
                            (*__tmp_46).put(
                                ({
                                    temporary!(__tmp_48 = (w).begin());
                                    temporary!(__tmp_49 = (w).end());
                                    reduce_26(
                                        LvalueRef::bind(
                                            &(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut par_1,
                                            )),
                                        ),
                                        RvalueRef::bind(&mut __tmp_48),
                                        RvalueRef::bind(&mut __tmp_49),
                                    )
                                }),
                            );
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                        &raw mut (*libcc2rs::cout_unsafe())
                    }
                } as *mut Stream),)
                {
                    (__tmp_45,) => {
                        (*__tmp_45).put(
                            ({
                                temporary!(__tmp_50 = (v).begin());
                                temporary!(__tmp_51 = (v).end());
                                temporary!(__tmp_52 = (w).begin());
                                temporary!(__tmp_53 = 0);
                                transform_reduce_28(
                                    LvalueRef::bind(
                                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut seq_0)),
                                    ),
                                    RvalueRef::bind(&mut __tmp_50),
                                    RvalueRef::bind(&mut __tmp_51),
                                    RvalueRef::bind(&mut __tmp_52),
                                    RvalueRef::bind(&mut __tmp_53),
                                )
                            }),
                        );
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_44,) => {
                    (*__tmp_44).put(
                        (({
                            temporary!(__tmp_54 = (v).begin());
                            temporary!(__tmp_55 = (v).end());
                            temporary!(
                                __tmp_56 = FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                                    unsafe {
                                        return ((x) > (0));
                                    }
                                })
                            );
                            count_if_10(
                                LvalueRef::bind(
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1)),
                                ),
                                RvalueRef::bind(&mut __tmp_54),
                                RvalueRef::bind(&mut __tmp_55),
                                RvalueRef::bind(&mut __tmp_56),
                            )
                        }) as i64),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_57 = (v).begin());
                temporary!(__tmp_58 = (v).end());
                temporary!(__tmp_59 = (w).begin());
                inclusive_scan_24(
                    &raw mut __v,
                    LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut seq_0))),
                    RvalueRef::bind(&mut __tmp_57),
                    RvalueRef::bind(&mut __tmp_58),
                    RvalueRef::bind(&mut __tmp_59),
                )
            });
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (w).begin();
        let mut __end1: RandomAccessIterator<i32> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            {
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
        }
    }
    {
        temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_73: FnPtr<fn(i32 ,) -> bool > = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_62 = {
                    ((match (
                        (temporary!(
                            __tmp_64,
                            ({
                                temporary!(__tmp_65 = (w).begin());
                                temporary!(__tmp_66 = (w).end());
                                let _args_3: *mut i32 = &mut (*(w).element((3_usize)));
                                find_15(
                                    &raw mut __tmp_64,
                                    LvalueRef::bind(
                                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1)),
                                    ),
                                    RvalueRef::bind(&mut __tmp_65),
                                    RvalueRef::bind(&mut __tmp_66),
                                    LvalueRef::bind(_args_3),
                                )
                            })
                        ) as *const RandomAccessIterator<i32>),
                        (&mut ((w).begin()) as *const RandomAccessIterator<i32>),
                    ) {
                        (__tmp_63, __tmp_67) => {
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (__tmp_63).bind_lvalue_const(),
                                (__tmp_67).bind_lvalue_const(),
                            );
                            __r
                        }
                    }) as i64)
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_62));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_61,) => {
                    (*__tmp_61).put(
                        (*((Indirection::indirection(
                            (temporary!(
                                __tmp_68,
                                ({
                                    temporary!(__tmp_69 = (w).begin());
                                    temporary!(__tmp_70 = (w).end());
                                    max_element_16(
                                        &raw mut __tmp_68,
                                        LvalueRef::bind(
                                            &(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut seq_0,
                                            )),
                                        ),
                                        RvalueRef::bind(&mut __tmp_69),
                                        RvalueRef::bind(&mut __tmp_70),
                                    )
                                })
                            ))
                            .bind_lvalue_const(),
                        ))
                        .as_ptr() as *mut i32)),
                    );
                    &raw mut (*__tmp_61)
                }
            } as *mut Stream),)
            {
                (__tmp_60,) => {
                    (*__tmp_60).put(
                        ({
                            temporary!(__tmp_71 = (w).begin());
                            temporary!(__tmp_72 = (w).end());
                            temporary!(
                                __tmp_73 = FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                                    unsafe {
                                        return ((x) == (0));
                                    }
                                })
                            );
                            any_of_7(
                                LvalueRef::bind(
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1)),
                                ),
                                RvalueRef::bind(&mut __tmp_71),
                                RvalueRef::bind(&mut __tmp_72),
                                RvalueRef::bind(&mut __tmp_73),
                            )
                        }),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    object!(s, (CxxVector<Vec<libc::c_char>>), |s| {
        temporary!(__tmp_74: [ Vec<libc::c_char> ; 5] = ZeroInitialization::zero_init());
        Constructor::construct(
            (s),
            ((&mut (CxxInitializerList::new(
                (temporary!(
                    __tmp_74 = [
                        std::slice::from_raw_parts(
                            (c"b".as_ptr()),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"b".as_ptr()),
                            (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"c".as_ptr()),
                            (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                        std::slice::from_raw_parts(
                            (c"a".as_ptr()),
                            (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                        )
                        .to_vec(),
                    ]
                ) as *const Vec<libc::c_char>),
                5,
            )))
                .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_75: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_76: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_75 = (s).begin());
            temporary!(__tmp_76 = (s).end());
            stable_sort_19(
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1))),
                RvalueRef::bind(&mut __tmp_75),
                RvalueRef::bind(&mut __tmp_76),
            )
        })
    };
    {
        temporary!(__tmp_79: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_80: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_78: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_77: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_81: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        CxxVector::erase_range(
            (&mut s).bind_lvalue(),
            (temporary!(
                __tmp_77,
                Constructor::construct(
                    (&raw mut __tmp_77),
                    ((temporary!(
                        __tmp_78,
                        ({
                            temporary!(__tmp_79 = (s).begin());
                            temporary!(__tmp_80 = (s).end());
                            unique_23(
                                &raw mut __tmp_78,
                                LvalueRef::bind(
                                    &(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1)),
                                ),
                                RvalueRef::bind(&mut __tmp_79),
                                RvalueRef::bind(&mut __tmp_80),
                            )
                        })
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_81,
                Constructor::construct(
                    (&raw mut __tmp_81),
                    ((&mut ((s).end())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(t, (CxxVector<Vec<libc::c_char>>), |t| {
        Constructor::construct((t), (((s).size()),))
    });
    {
        temporary!(__tmp_82: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_83: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_84: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
            ({
                temporary!(__tmp_82 = (s).begin());
                temporary!(__tmp_83 = (s).end());
                temporary!(__tmp_84 = (t).begin());
                copy_9(
                    &raw mut __v,
                    LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1))),
                    RvalueRef::bind(&mut __tmp_82),
                    RvalueRef::bind(&mut __tmp_83),
                    RvalueRef::bind(&mut __tmp_84),
                )
            });
        }
    };
    {
        temporary!(__tmp_88: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_89: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_90: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            {
                {
                    match ((match ((match (({
                        (*libcc2rs::cout_unsafe()).put((((t).size()) as u64));
                        &raw mut (*libcc2rs::cout_unsafe())
                    } as *mut Stream),)
                    {
                        (__tmp_87,) => {
                            (*__tmp_87).put_str(&string_bytes((&(*(t).element((0_usize))))));
                            &raw mut (*__tmp_87)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_86,) => {
                            (*__tmp_86).put_str(&string_bytes((&(*(t).element((2_usize))))));
                            &raw mut (*__tmp_86)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_85,) => {
                            (*__tmp_85).put(
                                ({
                                    temporary!(__tmp_88 = (s).begin());
                                    temporary!(__tmp_89 = (s).end());
                                    temporary!(__tmp_90 = (t).begin());
                                    equal_12(
                                        LvalueRef::bind(
                                            &(*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut seq_0,
                                            )),
                                        ),
                                        RvalueRef::bind(&mut __tmp_88),
                                        RvalueRef::bind(&mut __tmp_89),
                                        RvalueRef::bind(&mut __tmp_90),
                                    )
                                }),
                            );
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((true));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((false));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    {
        temporary!(__tmp_91: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_92: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_93: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_91 = (w).begin());
            temporary!(__tmp_92 = (w).end());
            temporary!(__tmp_93 = 3);
            fill_14(
                LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut par_1))),
                RvalueRef::bind(&mut __tmp_91),
                RvalueRef::bind(&mut __tmp_92),
                RvalueRef::bind(&mut __tmp_93),
            )
        })
    };
    {
        temporary!(__tmp_95: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_96: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            {
                let mut __tmp_94 = {
                    ({
                        temporary!(__tmp_95 = (w).begin());
                        temporary!(__tmp_96 = (w).end());
                        accumulate_32(
                            ParameterObject::bind(&mut __tmp_95),
                            ParameterObject::bind(&mut __tmp_96),
                            0,
                        )
                    })
                };
                (*libcc2rs::cout_unsafe()).put((__tmp_94));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    0
}
pub unsafe fn any_of_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> bool {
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
                return true;
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return false;
}
pub unsafe fn count_if_11(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> isize {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = 0_isize;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(
                (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)),
            ) {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return n;
}
pub unsafe fn equal_13(
    first1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) -> bool {
    let first1 = (first1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last1 = (last1.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let first2 = (first2.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first1).bind_lvalue_const(),
        (last1).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((&(*((Indirection::indirection((first1).bind_lvalue_const())).as_ptr()
                as *mut Vec<libc::c_char>)))
                == (&(*((Indirection::indirection((first2).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>))))
            {
                return false;
            }
            PrefixIncrement::prefix_increment((first2).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first1).bind_lvalue()).as_ptr();
    }
    return true;
}
pub unsafe fn transform_22(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    mut op: FnPtr<fn(i32) -> i32>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let out = (out.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((out).bind_lvalue_const())).as_ptr() as *mut i32)) = op
                .call(
                    (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                );
            PrefixIncrement::prefix_increment((out).bind_lvalue()).as_ptr();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct((__return), ((out).bind_rvalue(),));
    return;
}
pub unsafe fn sort_18(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        temporary!(__tmp_97: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_98: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_99: std_greater_void_ = ZeroInitialization::zero_init());
        stable_sort(
            (temporary!(
                __tmp_97,
                Constructor::construct((&raw mut __tmp_97), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_98,
                Constructor::construct((&raw mut __tmp_98), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object(),
            (temporary!(__tmp_99 = comp)).bind_parameter_object(),
        )
    };
}
pub unsafe fn stable_sort_20(
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>);
    {
        temporary!(__tmp_100: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_100,
                Constructor::construct((&raw mut __tmp_100), ((first).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_101,
                Constructor::construct((&raw mut __tmp_101), ((last).bind_lvalue_const(),))
            ))
            .bind_parameter_object()
            .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut Vec<libc::c_char> {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const Vec<libc::c_char>;
                let __b = __at(__y) as *const Vec<libc::c_char>;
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
pub unsafe fn accumulate_32(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            init = ((init)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return init;
}
pub unsafe fn reduce_27(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> i32 {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut sum: i32 = 0_i32;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = ((sum)
                + (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                    as *mut i32)));
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return sum;
}
pub unsafe fn transform_reduce_29(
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
pub unsafe fn inclusive_scan_25(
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
pub unsafe fn iota_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_greater_void_ {
    type InvocableResult = bool;
    unsafe fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = (f.as_ptr() as *mut Self);
        let args_1 = (args_1.as_ptr() as *mut i32);
        let args_2 = (args_2.as_ptr() as *mut i32);
        Self::operator_call_1_int_ref_int_ref(
            LvalueRef::bind(&raw const (*f)),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const seq_0);
    std::cell::LazyCell::force(&*&raw const par_1);
    std::cell::LazyCell::force(&*&raw const par_unseq_2);
    std::cell::LazyCell::force(&*&raw const is_execution_policy_v_3);
    std::cell::LazyCell::force(&*&raw const is_execution_policy_v_5);
}
