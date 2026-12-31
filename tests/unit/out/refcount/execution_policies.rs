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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_void_ {}
impl std_greater_void_ {
    pub fn operator_call_1_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return ({ (a.read()) } > { (b.read()) });
    }
    pub fn operator_call_1_int_ref_const_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<i32>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.const_cast();
        return ({ (a.read()) } > { (b.read()) });
    }
    pub fn operator_call_1_const_int_ref_int_ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.as_pointer();
        return ({ (a.read()) } > { (b.read()) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_execution_sequenced_policy {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_execution_parallel_policy {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_execution_parallel_unsequenced_policy {}
libcc2rs::shared_static!(
    pub static seq_0: Value<std_execution_sequenced_policy> =
        Rc::new(RefCell::new(<std_execution_sequenced_policy>::default()));
);
libcc2rs::shared_static!(
    pub static par_1: Value<std_execution_parallel_policy> =
        Rc::new(RefCell::new(<std_execution_parallel_policy>::default()));
);
libcc2rs::shared_static!(
    pub static par_unseq_2: Value<std_execution_parallel_unsequenced_policy> = Rc::new(
        RefCell::new(<std_execution_parallel_unsequenced_policy>::default()),
    );
);
libcc2rs::shared_static!(
    pub static is_execution_policy_v_3: Value<bool> = Rc::new(RefCell::new(true));
);
libcc2rs::shared_static!(
    pub static is_execution_policy_v_5: Value<bool> = Rc::new(RefCell::new(false));
);
pub fn any_of_7(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_0,
                Constructor::construct((__tmp_0.as_pointer()), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_1,
                Constructor::construct((__tmp_1.as_pointer()), (((args_2).clone()).bind_rvalue(),))
            );
            any_of_8(
                ParameterObject::bind(__tmp_0.as_pointer()),
                ParameterObject::bind(__tmp_1.as_pointer()),
                { (*args_3.upgrade().deref()).move_from() },
            )
        });
    };
}
pub fn copy_9(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_3: RvalueRef<RandomAccessIterator<Vec<i8>>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_2: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_2,
                Constructor::construct((__tmp_2.as_pointer()), (((args_1).clone()).bind_rvalue(),))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_3,
                Constructor::construct((__tmp_3.as_pointer()), (((args_2).clone()).bind_rvalue(),))
            ))
            .bind_parameter_object();
            let __out = (temporary!(
                __tmp_4,
                Constructor::construct((__tmp_4.as_pointer()), (((args_3).clone()).bind_rvalue(),))
            ))
            .bind_parameter_object();
            while NotEqualComparable::is_not_equal(
                __first.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <Vec<i8> as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                    Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                );
                PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
            }
            Constructor::construct((__return.clone()), (__out.as_pointer().bind_rvalue(),));
        }
    };
    return;
}
pub fn count_if_10(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<FnPtr<fn(i32) -> bool>>,
) -> isize {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_5,
                Constructor::construct((__tmp_5.as_pointer()), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_6,
                Constructor::construct((__tmp_6.as_pointer()), (((args_2).clone()).bind_rvalue(),))
            );
            count_if_11(
                ParameterObject::bind(__tmp_5.as_pointer()),
                ParameterObject::bind(__tmp_6.as_pointer()),
                { (*args_3.upgrade().deref()).move_from() },
            )
        });
    };
}
pub fn equal_12(
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_3: RvalueRef<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_7,
                Constructor::construct((__tmp_7.as_pointer()), (((args_1).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_8,
                Constructor::construct((__tmp_8.as_pointer()), (((args_2).clone()).bind_rvalue(),))
            );
            temporary!(
                __tmp_9,
                Constructor::construct((__tmp_9.as_pointer()), (((args_3).clone()).bind_rvalue(),))
            );
            equal_13(
                ParameterObject::bind(__tmp_7.as_pointer()),
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
            )
        });
    };
}
pub fn fill_14(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<i32>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_10,
                Constructor::construct(
                    (__tmp_10.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_11,
                Constructor::construct(
                    (__tmp_11.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __value = <i32>::reference_from((args_3.read()));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                <i32 as AssignableFrom<_>>::assign_from(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                );
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
        };
        return;
    };
}
pub fn find_15(
    __return: Ptr<RandomAccessIterator<i32>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: LvalueRef<i32>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_12,
                Constructor::construct(
                    (__tmp_12.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_13,
                Constructor::construct(
                    (__tmp_13.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __value = <i32>::reference_from((args_3.read()));
            while NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) && !Cpp17EqualityComparable::is_equal(
                Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                __value.clone(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
            }
            Constructor::construct((__return.clone()), (__it.as_pointer().bind_rvalue(),));
        }
    };
    return;
}
pub fn max_element_16(
    __return: Ptr<RandomAccessIterator<i32>>,
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_14,
                Constructor::construct(
                    (__tmp_14.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_15,
                Constructor::construct(
                    (__tmp_15.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            object!(__best, RandomAccessIterator<i32>, |__this| {
                Constructor::construct(__this, (__it.as_pointer().bind_lvalue_const(),))
            });
            if NotEqualComparable::is_not_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    if LessThanComparable::is_less(
                        Indirection::indirection(__best.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    ) {
                        CopyAssignable::copy_assign(
                            __best.as_pointer().bind_lvalue(),
                            __it.as_pointer().bind_lvalue_const(),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
            }
            Constructor::construct((__return.clone()), (__best.as_pointer().bind_rvalue(),));
        }
    };
    return;
}
pub fn sort_17(
    _a0: LvalueRef<Const<std_execution_parallel_unsequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<std_greater_void_>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_16,
                Constructor::construct(
                    (__tmp_16.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_17,
                Constructor::construct(
                    (__tmp_17.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            sort_18(
                ParameterObject::bind(__tmp_16.as_pointer()),
                ParameterObject::bind(__tmp_17.as_pointer()),
                { (*args_3.upgrade().deref()) },
            )
        });
        return;
    };
}
pub fn stable_sort_19(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<i8>>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_18,
                Constructor::construct(
                    (__tmp_18.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_19,
                Constructor::construct(
                    (__tmp_19.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            stable_sort_20(
                ParameterObject::bind(__tmp_18.as_pointer()),
                ParameterObject::bind(__tmp_19.as_pointer()),
            )
        });
        return;
    };
}
pub fn transform_21(
    __return: Ptr<RandomAccessIterator<i32>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<FnPtr<fn(i32) -> i32>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_22: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_20,
                Constructor::construct(
                    (__tmp_20.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_21,
                Constructor::construct(
                    (__tmp_21.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_22,
                Constructor::construct(
                    (__tmp_22.as_pointer()),
                    (((args_3).clone()).bind_rvalue(),)
                )
            );
            transform_22(
                __return.clone(),
                ParameterObject::bind(__tmp_20.as_pointer()),
                ParameterObject::bind(__tmp_21.as_pointer()),
                ParameterObject::bind(__tmp_22.as_pointer()),
                { (*args_4.upgrade().deref()).move_from() },
            )
        })
    };
    return;
}
pub fn unique_23(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<Vec<i8>>>,
    args_2: RvalueRef<RandomAccessIterator<Vec<i8>>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __it = (temporary!(
                __tmp_23,
                Constructor::construct(
                    (__tmp_23.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_24,
                Constructor::construct(
                    (__tmp_24.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            ))
            .bind_parameter_object();
            if Cpp17EqualityComparable::is_equal(
                __it.as_pointer().bind_lvalue_const(),
                __last.as_pointer().bind_lvalue_const(),
            ) {
                Constructor::construct((__return.clone()), (__last.as_pointer().bind_rvalue(),));
            } else {
                object!(__write, RandomAccessIterator<Vec<i8>>, |__this| {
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
                        <Vec<i8> as AssignableFrom<_>>::assign_from(
                            Indirection::indirection(__write.as_pointer().bind_lvalue_const()),
                            Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                        );
                    }
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                Constructor::construct((__return.clone()), (__write.as_pointer().bind_rvalue(),));
            }
        }
    };
    return;
}
pub fn inclusive_scan_24(
    __return: Ptr<RandomAccessIterator<i32>>,
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
) {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    {
        temporary!(__tmp_25: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_25,
                Constructor::construct(
                    (__tmp_25.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_26,
                Constructor::construct(
                    (__tmp_26.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_27,
                Constructor::construct(
                    (__tmp_27.as_pointer()),
                    (((args_3).clone()).bind_rvalue(),)
                )
            );
            inclusive_scan_25(
                __return.clone(),
                ParameterObject::bind(__tmp_25.as_pointer()),
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
            )
        })
    };
    return;
}
pub fn reduce_26(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
) -> i32 {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_28,
                Constructor::construct(
                    (__tmp_28.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_29,
                Constructor::construct(
                    (__tmp_29.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            reduce_27(
                ParameterObject::bind(__tmp_28.as_pointer()),
                ParameterObject::bind(__tmp_29.as_pointer()),
            )
        });
    };
}
pub fn transform_reduce_28(
    _a0: LvalueRef<Const<std_execution_sequenced_policy>>,
    args_1: RvalueRef<RandomAccessIterator<i32>>,
    args_2: RvalueRef<RandomAccessIterator<i32>>,
    args_3: RvalueRef<RandomAccessIterator<i32>>,
    args_4: RvalueRef<i32>,
) -> i32 {
    let _a0 = _a0.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    let args_3 = args_3.as_pointer();
    let args_4 = args_4.as_pointer();
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_30,
                Constructor::construct(
                    (__tmp_30.as_pointer()),
                    (((args_1).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_31,
                Constructor::construct(
                    (__tmp_31.as_pointer()),
                    (((args_2).clone()).bind_rvalue(),)
                )
            );
            temporary!(
                __tmp_32,
                Constructor::construct(
                    (__tmp_32.as_pointer()),
                    (((args_3).clone()).bind_rvalue(),)
                )
            );
            transform_reduce_29(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                ParameterObject::bind(__tmp_32.as_pointer()),
                (args_4.read()),
            )
        });
    };
}
pub fn for_each_30(
    _a0: LvalueRef<Const<std_execution_parallel_policy>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    f: FnPtr<fn(LvalueRef<i32>)>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a0 = _a0.const_cast();
    let f: Value<FnPtr<fn(LvalueRef<i32>)>> = Rc::new(RefCell::new(f));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            ({
                (*f.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            });
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct(
        (v),
        ((10_usize),)
    ));
    {
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_33 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_34 = Rc::new(RefCell::new((v).end())));
            iota_31(
                ParameterObject::bind(__tmp_33.as_pointer()),
                ParameterObject::bind(__tmp_34.as_pointer()),
                -4_i32,
            )
        })
    };
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_35 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_36 = Rc::new(RefCell::new((v).end())));
            for_each_30(
                LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                ParameterObject::bind(__tmp_35.as_pointer()),
                ParameterObject::bind(__tmp_36.as_pointer()),
                FnPtr::<fn(LvalueRef<i32>)>::new(|x: LvalueRef<i32>| {
                    let x = x.as_pointer();
                    x.write((((x.read()) * 7) % 11));
                }),
            )
        })
    };
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_39: Value<std_greater_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_37 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_38 = Rc::new(RefCell::new((v).end())));
            temporary!(__tmp_39 = Rc::new(RefCell::new(<std_greater_void_>::default())));
            sort_17(
                LvalueRef::bind(par_unseq_2.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_37.as_pointer()),
                RvalueRef::bind(__tmp_38.as_pointer()),
                RvalueRef::bind(__tmp_39.as_pointer()),
            )
        })
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    object!(mut w, (CxxVector<i32>), |w| CxxVector::construct(
        (w),
        (((v).size()),)
    ));
    object!(end, (RandomAccessIterator<i32>), |end| {
        temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_40 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_41 = Rc::new(RefCell::new((v).end())));
            temporary!(__tmp_42 = Rc::new(RefCell::new((w).begin())));
            temporary!(
                __tmp_43 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                    |mut x: i32| -> i32 {
                        {
                            return (x * x);
                        }
                    }
                )))
            );
            transform_21(
                end.clone(),
                LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_40.as_pointer()),
                RvalueRef::bind(__tmp_41.as_pointer()),
                RvalueRef::bind(__tmp_42.as_pointer()),
                RvalueRef::bind(__tmp_43.as_pointer()),
            )
        })
    });
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<FnPtr<fn(i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    match (
                        {
                            match (
                                {
                                    let mut __tmp_47 = {
                                        (Cpp17EqualityComparable::is_equal(
                                            (end.as_pointer()).bind_lvalue_const(),
                                            ((Rc::new(RefCell::new((w).end()))).as_pointer())
                                                .bind_lvalue_const(),
                                        ))
                                    };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
                                    libcc2rs::cout()
                                },
                                {
                                    ({
                                        temporary!(__tmp_49 = Rc::new(RefCell::new((w).begin())));
                                        temporary!(__tmp_50 = Rc::new(RefCell::new((w).end())));
                                        reduce_26(
                                            LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                                            RvalueRef::bind(__tmp_49.as_pointer()),
                                            RvalueRef::bind(__tmp_50.as_pointer()),
                                        )
                                    })
                                },
                            ) {
                                (__tmp_46, mut __tmp_48) => {
                                    __tmp_46.with_mut(|__v: &mut Stream| __v.put((__tmp_48)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                libcc2rs::cout()
                            }
                        },
                        {
                            ({
                                temporary!(__tmp_52 = Rc::new(RefCell::new((v).begin())));
                                temporary!(__tmp_53 = Rc::new(RefCell::new((v).end())));
                                temporary!(__tmp_54 = Rc::new(RefCell::new((w).begin())));
                                temporary!(__tmp_55 = Rc::new(RefCell::new(0)));
                                transform_reduce_28(
                                    LvalueRef::bind(seq_0.with(|v| v.as_pointer())),
                                    RvalueRef::bind(__tmp_52.as_pointer()),
                                    RvalueRef::bind(__tmp_53.as_pointer()),
                                    RvalueRef::bind(__tmp_54.as_pointer()),
                                    RvalueRef::bind(__tmp_55.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_45, mut __tmp_51) => {
                            __tmp_45.with_mut(|__v: &mut Stream| __v.put((__tmp_51)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                {
                    (({
                        temporary!(__tmp_57 = Rc::new(RefCell::new((v).begin())));
                        temporary!(__tmp_58 = Rc::new(RefCell::new((v).end())));
                        temporary!(
                            __tmp_59 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> bool>::new(
                                |mut x: i32| -> bool {
                                    {
                                        return (x > 0);
                                    }
                                }
                            )))
                        );
                        count_if_10(
                            LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                            RvalueRef::bind(__tmp_57.as_pointer()),
                            RvalueRef::bind(__tmp_58.as_pointer()),
                            RvalueRef::bind(__tmp_59.as_pointer()),
                        )
                    }) as i64)
                },
            ) {
                (__tmp_44, mut __tmp_56) => {
                    __tmp_44.with_mut(|__v: &mut Stream| __v.put((__tmp_56)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_61: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_60 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_61 = Rc::new(RefCell::new((v).end())));
                temporary!(__tmp_62 = Rc::new(RefCell::new((w).begin())));
                inclusive_scan_24(
                    __v.as_pointer(),
                    LvalueRef::bind(seq_0.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_60.as_pointer()),
                    RvalueRef::bind(__tmp_61.as_pointer()),
                    RvalueRef::bind(__tmp_62.as_pointer()),
                )
            });
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((w).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((w).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                ((Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read());
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_76: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_77: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_78: Value<FnPtr<fn(i32 ,) -> bool > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_65 = {
                            ((match (
                                temporary!(
                                    __tmp_67,
                                    ({
                                        temporary!(__tmp_68 = Rc::new(RefCell::new((w).begin())));
                                        temporary!(__tmp_69 = Rc::new(RefCell::new((w).end())));
                                        find_15(
                                            __tmp_67.as_pointer(),
                                            LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                                            RvalueRef::bind(__tmp_68.as_pointer()),
                                            RvalueRef::bind(__tmp_69.as_pointer()),
                                            LvalueRef::bind((w).element((3_usize))),
                                        )
                                    })
                                ),
                                (Rc::new(RefCell::new((w).begin()))).as_pointer(),
                            ) {
                                (__tmp_66, __tmp_70) => {
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((__tmp_66).clone()).bind_lvalue_const(),
                                        ((__tmp_70).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }
                            }) as i64)
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_65)));
                        libcc2rs::cout()
                    },
                    {
                        ((Indirection::indirection(
                            (temporary!(
                                __tmp_72,
                                ({
                                    temporary!(__tmp_73 = Rc::new(RefCell::new((w).begin())));
                                    temporary!(__tmp_74 = Rc::new(RefCell::new((w).end())));
                                    max_element_16(
                                        __tmp_72.as_pointer(),
                                        LvalueRef::bind(seq_0.with(|v| v.as_pointer())),
                                        RvalueRef::bind(__tmp_73.as_pointer()),
                                        RvalueRef::bind(__tmp_74.as_pointer()),
                                    )
                                })
                            ))
                            .bind_lvalue_const(),
                        ))
                        .as_pointer()
                        .read())
                    },
                ) {
                    (__tmp_64, mut __tmp_71) => {
                        __tmp_64.with_mut(|__v: &mut Stream| __v.put((__tmp_71)));
                        (__tmp_64).clone()
                    }
                },
                {
                    ({
                        temporary!(__tmp_76 = Rc::new(RefCell::new((w).begin())));
                        temporary!(__tmp_77 = Rc::new(RefCell::new((w).end())));
                        temporary!(
                            __tmp_78 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> bool>::new(
                                |mut x: i32| -> bool {
                                    {
                                        return (x == 0);
                                    }
                                }
                            )))
                        );
                        any_of_7(
                            LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                            RvalueRef::bind(__tmp_76.as_pointer()),
                            RvalueRef::bind(__tmp_77.as_pointer()),
                            RvalueRef::bind(__tmp_78.as_pointer()),
                        )
                    })
                },
            ) {
                (__tmp_63, mut __tmp_75) => {
                    __tmp_63.with_mut(|__v: &mut Stream| __v.put((__tmp_75)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    object!(s, (CxxVector<Vec<i8>>), |s| {
        temporary!(__tmp_79: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (s.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(
                    __tmp_79 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay()),
                5,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_80: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_80 = Rc::new(RefCell::new((*s.borrow()).begin())));
            temporary!(__tmp_81 = Rc::new(RefCell::new((*s.borrow()).end())));
            stable_sort_19(
                LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_80.as_pointer()),
                RvalueRef::bind(__tmp_81.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_84: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_83: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_82: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (s.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_82,
                Constructor::construct(
                    (__tmp_82.as_pointer()),
                    ((temporary!(
                        __tmp_83,
                        ({
                            temporary!(__tmp_84 = Rc::new(RefCell::new((*s.borrow()).begin())));
                            temporary!(__tmp_85 = Rc::new(RefCell::new((*s.borrow()).end())));
                            unique_23(
                                __tmp_83.as_pointer(),
                                LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                                RvalueRef::bind(__tmp_84.as_pointer()),
                                RvalueRef::bind(__tmp_85.as_pointer()),
                            )
                        })
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_86,
                Constructor::construct(
                    (__tmp_86.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*s.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    object!(mut t, (CxxVector<Vec<i8>>), |t| CxxVector::construct(
        (t),
        (({ (*s.borrow()).size() }),)
    ));
    {
        temporary!(__tmp_87: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_88: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            ({
                temporary!(__tmp_87 = Rc::new(RefCell::new((*s.borrow()).begin())));
                temporary!(__tmp_88 = Rc::new(RefCell::new((*s.borrow()).end())));
                temporary!(__tmp_89 = Rc::new(RefCell::new((t).begin())));
                copy_9(
                    __v.as_pointer(),
                    LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                    RvalueRef::bind(__tmp_87.as_pointer()),
                    RvalueRef::bind(__tmp_88.as_pointer()),
                    RvalueRef::bind(__tmp_89.as_pointer()),
                )
            });
        }
    };
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                {
                    match (
                        match (
                            match (
                                {
                                    let mut __tmp_93 = { (((t).size()) as u64) };
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((__tmp_93)));
                                    libcc2rs::cout()
                                },
                                { (*(t).element((0_usize)).upgrade().deref()).clone() },
                            ) {
                                (__tmp_92, mut __tmp_94) => {
                                    __tmp_92.with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&__tmp_94)))
                                    });
                                    (__tmp_92).clone()
                                }
                            },
                            { (*(t).element((2_usize)).upgrade().deref()).clone() },
                        ) {
                            (__tmp_91, mut __tmp_95) => {
                                __tmp_91.with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&__tmp_95)))
                                });
                                (__tmp_91).clone()
                            }
                        },
                        {
                            ({
                                temporary!(__tmp_97 = Rc::new(RefCell::new((*s.borrow()).begin())));
                                temporary!(__tmp_98 = Rc::new(RefCell::new((*s.borrow()).end())));
                                temporary!(__tmp_99 = Rc::new(RefCell::new((t).begin())));
                                equal_12(
                                    LvalueRef::bind(seq_0.with(|v| v.as_pointer())),
                                    RvalueRef::bind(__tmp_97.as_pointer()),
                                    RvalueRef::bind(__tmp_98.as_pointer()),
                                    RvalueRef::bind(__tmp_99.as_pointer()),
                                )
                            })
                        },
                    ) {
                        (__tmp_90, mut __tmp_96) => {
                            __tmp_90.with_mut(|__v: &mut Stream| __v.put((__tmp_96)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((false)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    {
        temporary!(__tmp_100: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_100 = Rc::new(RefCell::new((w).begin())));
            temporary!(__tmp_101 = Rc::new(RefCell::new((w).end())));
            temporary!(__tmp_102 = Rc::new(RefCell::new(3)));
            fill_14(
                LvalueRef::bind(par_1.with(|v| v.as_pointer())),
                RvalueRef::bind(__tmp_100.as_pointer()),
                RvalueRef::bind(__tmp_101.as_pointer()),
                RvalueRef::bind(__tmp_102.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_104: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_105: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                let mut __tmp_103 = {
                    ({
                        temporary!(__tmp_104 = Rc::new(RefCell::new((w).begin())));
                        temporary!(__tmp_105 = Rc::new(RefCell::new((w).end())));
                        accumulate_32(
                            ParameterObject::bind(__tmp_104.as_pointer()),
                            ParameterObject::bind(__tmp_105.as_pointer()),
                            0,
                        )
                    })
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_103)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
pub fn any_of_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: FnPtr<fn(i32) -> bool>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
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
                return true;
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return false;
}
pub fn count_if_11(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: FnPtr<fn(i32) -> bool>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    let mut n: isize = 0_isize;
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
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn equal_13(
    first1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last1: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first2: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) -> bool {
    let first1 = first1.as_pointer();
    let last1 = last1.as_pointer();
    let first2 = first2.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first1).clone()).bind_lvalue_const(),
        ((last1).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if !((&(*(Indirection::indirection(((first1).clone()).bind_lvalue_const()))
                .as_pointer()
                .upgrade()
                .deref()))
                == (&(*(Indirection::indirection(((first2).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .upgrade()
                    .deref())))
            {
                return false;
            }
            PrefixIncrement::prefix_increment(((first2).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first1).clone()).bind_lvalue()).as_pointer();
    }
    return true;
}
pub fn transform_22(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: ParameterObject<RandomAccessIterator<i32>>,
    op: FnPtr<fn(i32) -> i32>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let op: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(op));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            let __rhs = ({
                (*op.borrow()).call(
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read()),
                )
            });
            (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(__rhs);
            PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct((__return.clone()), (((out).clone()).bind_rvalue(),));
    return;
}
pub fn sort_18(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_void_,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_106: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_107: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort(
            (temporary!(
                __tmp_106,
                Constructor::construct(
                    (__tmp_106.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_107,
                Constructor::construct(
                    (__tmp_107.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            ((Rc::new(RefCell::new(comp))).as_pointer()).bind_parameter_object(),
        )
    };
}
pub fn stable_sort_20(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_108: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_109: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_108,
                Constructor::construct(
                    (__tmp_108.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_109,
                Constructor::construct(
                    (__tmp_109.as_pointer()),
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
            let __at = |__i: isize| -> Ptr<Vec<i8>> {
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
pub fn accumulate_32(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut init: i32,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            init = (init
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return init;
}
pub fn reduce_27(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> i32 {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut sum: i32 = 0_i32;
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            sum = (sum
                + ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return sum;
}
pub fn transform_reduce_29(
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
pub fn inclusive_scan_25(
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
pub fn iota_31(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for std_greater_void_ {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        ({
            Self::operator_call_1_int_ref_int_ref(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        })
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = seq_0.with(|_| ());
    let _ = par_1.with(|_| ());
    let _ = par_unseq_2.with(|_| ());
    let _ = is_execution_policy_v_3.with(|_| ());
    let _ = is_execution_policy_v_5.with(|_| ());
}
