extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    object: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind((object).clone()), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    object: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind(field_ptr!(object, __base)), args.read()) };
}
pub fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<
                fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    object: RvalueRef<Ptr<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return {
        (f.read()).call(
            LvalueRef::bind({ (*object.upgrade().deref()).clone() }),
            args.read(),
        )
    };
}
pub fn __cpp2rust_invoke_memfun_deref_3(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    object: RvalueRef<Ptr<p1_3_member_function_with_pointer_AccumulatesCalls>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return { (f.read()).call(LvalueRef::bind(object.read()), args.read()) };
}
pub fn __cpp2rust_invoke_memobj_ref_4(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<i32>(f.read()));
}
pub fn __cpp2rust_invoke_memobj_ref_5(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((field_ptr!(object, __base)).member::<i32>(f.read()));
}
pub fn __cpp2rust_invoke_memobj_ref_6(
    f: LvalueRef<DataMemberPointer>,
    object: RvalueRef<Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind(({ (*object.upgrade().deref()).clone() }).member::<i32>(f.read()));
}
pub fn __cpp2rust_invoke_memobj_deref_7(
    f: LvalueRef<DataMemberPointer>,
    object: RvalueRef<Ptr<p1_6_data_member_with_pointer_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object.read()).member::<i32>(f.read()));
}
pub fn __invoke_8(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_0(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_1(
                    LvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<
                fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<Ptr<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return {
                __cpp2rust_invoke_memfun_ref_2(
                    LvalueRef::bind((f).clone()),
                    RvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            };
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: RvalueRef<Ptr<p1_3_member_function_with_pointer_AccumulatesCalls>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                return {
                    __cpp2rust_invoke_memfun_deref_3(
                        LvalueRef::bind((f).clone()),
                        RvalueRef::bind((args_1).clone()),
                        RvalueRef::bind((args_2).clone()),
                    )
                };
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_12(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_4(
                                LvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_5(
                                LvalueRef::bind((f).clone()),
                                LvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_14(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_6(
                                LvalueRef::bind((f).clone()),
                                RvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<Ptr<p1_6_data_member_with_pointer_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_deref_7(
                                LvalueRef::bind((f).clone()),
                                RvalueRef::bind((args).clone()),
                            )
                        })
                        .as_pointer(),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
thread_local!(
    pub static in_place_index_16: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
thread_local!(
    pub static disable_sized_range_17: Value<bool> = Rc::new(RefCell::new(false));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_1_member_function_with_object_AccumulatesCalls {
    #[offset(0)]
    pub total: i32,
}
impl p1_1_member_function_with_object_AccumulatesCalls {
    pub fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return field!(this, total).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_1_member_function_with_object_AccumulatesCalls {
    fn default() -> Self {
        { p1_1_member_function_with_object_AccumulatesCalls { total: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_1_member_function_with_object_InheritsAccumulator {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p1_1_member_function_with_object_AccumulatesCalls,
}
impl p1_1_member_function_with_object_InheritsAccumulator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_1_member_function_with_object_InheritsAccumulator {
    fn default() -> Self {
        {
            p1_1_member_function_with_object_InheritsAccumulator {
                __base: <p1_1_member_function_with_object_AccumulatesCalls>::default(),
            }
        }
    }
}
pub fn test_18() {
    let pmf: Value<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
    >::new(
        p1_1_member_function_with_object_AccumulatesCalls::add,
    ))));
    let obj: Value<p1_1_member_function_with_object_AccumulatesCalls> = Rc::new(RefCell::new(
        <p1_1_member_function_with_object_AccumulatesCalls>::default(),
    ));
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_0 = Rc::new(RefCell::new(3)));
                invoke_19(
                    LvalueRef::bind(pmf.as_pointer()),
                    LvalueRef::bind(obj.as_pointer()),
                    RvalueRef::bind(__tmp_0.as_pointer()),
                )
            }) == 3
        )
    };
    assert!({ (*obj.borrow()).total } == 3);
    let derived: Value<p1_1_member_function_with_object_InheritsAccumulator> = Rc::new(
        RefCell::new(<p1_1_member_function_with_object_InheritsAccumulator>::default()),
    );
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_1 = Rc::new(RefCell::new(4)));
                invoke_20(
                    LvalueRef::bind(pmf.as_pointer()),
                    LvalueRef::bind(derived.as_pointer()),
                    RvalueRef::bind(__tmp_1.as_pointer()),
                )
            }) == 4
        )
    };
    assert!({ { (*derived.borrow()).__base }.total } == 4);
    assert!({ (*obj.borrow()).total } == 3);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    #[offset(0)]
    pub total: i32,
}
impl p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    pub fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return field!(this, total).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    fn default() -> Self {
        { p1_2_member_function_with_reference_wrapper_AccumulatesCalls { total: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p1_2_member_function_with_reference_wrapper_AccumulatesCalls,
}
impl p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    fn default() -> Self {
        {
            p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
                __base: <p1_2_member_function_with_reference_wrapper_AccumulatesCalls>::default(),
            }
        }
    }
}
pub fn test_21() {
    let pmf: Value<
        MemberFunctionPointer<
            FnPtr<
                fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>, i32) -> i32,
    >::new(
        p1_2_member_function_with_reference_wrapper_AccumulatesCalls::add,
    ))));
    let obj: Value<p1_2_member_function_with_reference_wrapper_AccumulatesCalls> = Rc::new(
        RefCell::new(<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>::default()),
    );
    {
        temporary!(__tmp_2: Value<Ptr<p1_2_member_function_with_reference_wrapper_AccumulatesCalls> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new({ ref_22(LvalueRef::bind(obj.as_pointer()),) }))
                );
                temporary!(__tmp_3 = Rc::new(RefCell::new(3)));
                invoke_23(
                    LvalueRef::bind(pmf.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                )
            }) == 3
        )
    };
    assert!({ (*obj.borrow()).total } == 3);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_3_member_function_with_pointer_AccumulatesCalls {
    #[offset(0)]
    pub total: i32,
}
impl p1_3_member_function_with_pointer_AccumulatesCalls {
    pub fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, total).with_mut(|__v| *__v = *__v + amount)
        };
        return field!(this, total).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_3_member_function_with_pointer_AccumulatesCalls {
    fn default() -> Self {
        { p1_3_member_function_with_pointer_AccumulatesCalls { total: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct p1_3_member_function_with_pointer_InheritsAccumulator {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: p1_3_member_function_with_pointer_AccumulatesCalls,
}
impl p1_3_member_function_with_pointer_InheritsAccumulator {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_3_member_function_with_pointer_InheritsAccumulator {
    fn default() -> Self {
        {
            p1_3_member_function_with_pointer_InheritsAccumulator {
                __base: <p1_3_member_function_with_pointer_AccumulatesCalls>::default(),
            }
        }
    }
}
pub fn test_24() {
    let pmf: Value<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32>,
        >,
    > = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
        fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32,
    >::new(
        p1_3_member_function_with_pointer_AccumulatesCalls::add,
    ))));
    let obj: Value<p1_3_member_function_with_pointer_AccumulatesCalls> = Rc::new(RefCell::new(
        <p1_3_member_function_with_pointer_AccumulatesCalls>::default(),
    ));
    {
        temporary!(__tmp_4: Value<Ptr< p1_3_member_function_with_pointer_AccumulatesCalls > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ({
                temporary!(__tmp_4 = Rc::new(RefCell::new(obj.as_pointer())));
                temporary!(__tmp_5 = Rc::new(RefCell::new(3)));
                invoke_25(
                    LvalueRef::bind(pmf.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                )
            }) == 3
        )
    };
    assert!({ (*obj.borrow()).total } == 3);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_4_data_member_with_object_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_4_data_member_with_object_InheritsTwoInts {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p1_4_data_member_with_object_HasTwoInts,
}
pub fn test_26() {
    let pm: Value<DataMemberPointer> = Rc::new(RefCell::new(DataMemberPointer::from_offset(
        offset_of_field!(p1_4_data_member_with_object_HasTwoInts, second) as isize,
    )));
    let obj: Value<p1_4_data_member_with_object_HasTwoInts> =
        Rc::new(RefCell::new(p1_4_data_member_with_object_HasTwoInts {
            first: 3,
            second: 4,
        }));
    assert!(
        (({
            invoke_27(
                LvalueRef::bind(pm.as_pointer()),
                LvalueRef::bind(obj.as_pointer()),
            )
        })
        .as_pointer()
        .read())
            == 4
    );
    ({
        invoke_27(
            LvalueRef::bind(pm.as_pointer()),
            LvalueRef::bind(obj.as_pointer()),
        )
    })
    .as_pointer()
    .write(5);
    assert!({ (*obj.borrow()).second } == 5);
    assert!({ (*obj.borrow()).first } == 3);
    let derived: Value<p1_4_data_member_with_object_InheritsTwoInts> =
        Rc::new(RefCell::new(p1_4_data_member_with_object_InheritsTwoInts {
            __base: p1_4_data_member_with_object_HasTwoInts {
                first: 6,
                second: 7,
            },
        }));
    assert!(
        (({
            invoke_28(
                LvalueRef::bind(pm.as_pointer()),
                LvalueRef::bind(derived.as_pointer()),
            )
        })
        .as_pointer()
        .read())
            == 7
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_5_data_member_with_reference_wrapper_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_5_data_member_with_reference_wrapper_InheritsTwoInts {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p1_5_data_member_with_reference_wrapper_HasTwoInts,
}
pub fn test_29() {
    let pm: Value<DataMemberPointer> = Rc::new(RefCell::new(DataMemberPointer::from_offset(
        offset_of_field!(p1_5_data_member_with_reference_wrapper_HasTwoInts, second) as isize,
    )));
    let obj: Value<p1_5_data_member_with_reference_wrapper_HasTwoInts> = Rc::new(RefCell::new(
        p1_5_data_member_with_reference_wrapper_HasTwoInts {
            first: 3,
            second: 4,
        },
    ));
    {
        temporary!(__tmp_6: Value<Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_6 = Rc::new(RefCell::new({ ref_30(LvalueRef::bind(obj.as_pointer()),) }))
                );
                invoke_31(
                    LvalueRef::bind(pm.as_pointer()),
                    RvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 4
        )
    };
    {
        temporary!(__tmp_7: Value<Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new({ ref_30(LvalueRef::bind(obj.as_pointer()),) }))
            );
            invoke_31(
                LvalueRef::bind(pm.as_pointer()),
                RvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
        .as_pointer()
        .write(5)
    };
    assert!({ (*obj.borrow()).second } == 5);
    assert!({ (*obj.borrow()).first } == 3);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_6_data_member_with_pointer_HasTwoInts {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p1_6_data_member_with_pointer_InheritsTwoInts {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: p1_6_data_member_with_pointer_HasTwoInts,
}
pub fn test_32() {
    let pm: Value<DataMemberPointer> = Rc::new(RefCell::new(DataMemberPointer::from_offset(
        offset_of_field!(p1_6_data_member_with_pointer_HasTwoInts, second) as isize,
    )));
    let obj: Value<p1_6_data_member_with_pointer_HasTwoInts> =
        Rc::new(RefCell::new(p1_6_data_member_with_pointer_HasTwoInts {
            first: 3,
            second: 4,
        }));
    {
        temporary!(__tmp_8: Value<Ptr< p1_6_data_member_with_pointer_HasTwoInts > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_8 = Rc::new(RefCell::new(obj.as_pointer())));
                invoke_33(
                    LvalueRef::bind(pm.as_pointer()),
                    RvalueRef::bind(__tmp_8.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 4
        )
    };
    {
        temporary!(__tmp_9: Value<Ptr< p1_6_data_member_with_pointer_HasTwoInts > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_9 = Rc::new(RefCell::new(obj.as_pointer())));
            invoke_33(
                LvalueRef::bind(pm.as_pointer()),
                RvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
        .as_pointer()
        .write(5)
    };
    assert!({ (*obj.borrow()).second } == 5);
    assert!({ (*obj.borrow()).first } == 3);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_18()
    };
    {
        test_21()
    };
    {
        test_24()
    };
    {
        test_26()
    };
    {
        test_29()
    };
    {
        test_32()
    };
    return 0;
}
pub fn invoke_19(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        __invoke_8(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    };
}
pub fn invoke_20(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        __invoke_9(
            LvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    };
}
pub fn invoke_23(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<
                fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<Ptr<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        __invoke_10(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    };
}
pub fn invoke_25(
    f: LvalueRef<
        MemberFunctionPointer<
            FnPtr<fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32>,
        >,
    >,
    args_1: RvalueRef<Ptr<p1_3_member_function_with_pointer_AccumulatesCalls>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return {
        __invoke_11(
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    };
}
pub fn invoke_27(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_12(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_28(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_13(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_31(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_14(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_33(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<Ptr<p1_6_data_member_with_pointer_HasTwoInts>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_15(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn ref_22(
    object: LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
) -> Ptr<p1_2_member_function_with_reference_wrapper_AccumulatesCalls> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn ref_30(
    object: LvalueRef<p1_5_data_member_with_reference_wrapper_HasTwoInts>,
) -> Ptr<p1_5_data_member_with_reference_wrapper_HasTwoInts> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_16.with(|_| ());
    let _ = disable_sized_range_17.with(|_| ());
}
