#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn __cpp2rust_invoke_memfun_ref_0(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    object: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let object = (object.as_ptr() as *mut p1_1_member_function_with_object_AccumulatesCalls);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(object), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_1(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    object: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let object = (object.as_ptr() as *mut p1_1_member_function_with_object_InheritsAccumulator);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(&mut (*object).__base), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_ref_2(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    object: RvalueRef<*mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let object =
        (object.as_ptr() as *mut *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind((*object)), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_3(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    object: RvalueRef<*mut p1_3_member_function_with_pointer_AccumulatesCalls>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let object = (object.as_ptr() as *mut *mut p1_3_member_function_with_pointer_AccumulatesCalls);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(&mut (*(*object))), (*args));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_4(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut p1_4_data_member_with_object_HasTwoInts);
    return LvalueRef::bind(&mut (*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_5(
    f: LvalueRef<DataMemberPointer>,
    object: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut p1_4_data_member_with_object_InheritsTwoInts);
    return LvalueRef::bind(
        &mut (*(&mut (*object).__base as *mut p1_4_data_member_with_object_HasTwoInts)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_6(
    f: LvalueRef<DataMemberPointer>,
    object: RvalueRef<*mut p1_5_data_member_with_reference_wrapper_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut *mut p1_5_data_member_with_reference_wrapper_HasTwoInts);
    return LvalueRef::bind(&mut (*(*object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_deref_7(
    f: LvalueRef<DataMemberPointer>,
    object: RvalueRef<*mut p1_6_data_member_with_pointer_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut *mut p1_6_data_member_with_pointer_HasTwoInts);
    return LvalueRef::bind(
        &mut (*(&mut (*(*object)) as *mut p1_6_data_member_with_pointer_HasTwoInts)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __invoke_8(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut p1_1_member_function_with_object_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            return __cpp2rust_invoke_memfun_ref_0(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut p1_1_member_function_with_object_InheritsAccumulator);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            return __cpp2rust_invoke_memfun_ref_1(
                LvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<*mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let args_1 =
        (args_1.as_ptr() as *mut *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            return __cpp2rust_invoke_memfun_ref_2(
                LvalueRef::bind(f),
                RvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<*mut p1_3_member_function_with_pointer_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut *mut p1_3_member_function_with_pointer_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_3(
                    LvalueRef::bind(f),
                    RvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut p1_4_data_member_with_object_HasTwoInts);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_4(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut p1_4_data_member_with_object_InheritsTwoInts);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_5(LvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<*mut p1_5_data_member_with_reference_wrapper_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut p1_5_data_member_with_reference_wrapper_HasTwoInts);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_6(LvalueRef::bind(f), RvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<*mut p1_6_data_member_with_pointer_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut p1_6_data_member_with_pointer_HasTwoInts);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_deref_7(
                            LvalueRef::bind(f),
                            RvalueRef::bind(args),
                        ))
                        .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_1_member_function_with_object_AccumulatesCalls {
    pub total: i32,
}
impl p1_1_member_function_with_object_AccumulatesCalls {
    pub unsafe fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = (this.as_ptr() as *mut p1_1_member_function_with_object_AccumulatesCalls);
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_1_member_function_with_object_AccumulatesCalls {
    fn default() -> Self {
        unsafe { p1_1_member_function_with_object_AccumulatesCalls { total: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_1_member_function_with_object_InheritsAccumulator {
    pub __base: p1_1_member_function_with_object_AccumulatesCalls,
}
impl Upcast<p1_1_member_function_with_object_AccumulatesCalls>
    for p1_1_member_function_with_object_InheritsAccumulator
{
    unsafe fn upcast(
        __p: *mut p1_1_member_function_with_object_InheritsAccumulator,
    ) -> *mut p1_1_member_function_with_object_AccumulatesCalls {
        (base_ptr!(__p, __base) as *mut p1_1_member_function_with_object_AccumulatesCalls)
    }
}
impl Downcast<p1_1_member_function_with_object_InheritsAccumulator>
    for p1_1_member_function_with_object_AccumulatesCalls
{
    unsafe fn downcast(
        __p: *mut p1_1_member_function_with_object_AccumulatesCalls,
    ) -> *mut p1_1_member_function_with_object_InheritsAccumulator {
        (derived_ptr!(
            __p,
            p1_1_member_function_with_object_InheritsAccumulator,
            __base
        ) as *mut p1_1_member_function_with_object_InheritsAccumulator)
    }
}
impl p1_1_member_function_with_object_InheritsAccumulator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_1_member_function_with_object_InheritsAccumulator {
    fn default() -> Self {
        unsafe {
            p1_1_member_function_with_object_InheritsAccumulator {
                __base: <p1_1_member_function_with_object_AccumulatesCalls>::default(),
            }
        }
    }
}
pub unsafe fn test_16() {
    let mut pmf: MemberFunctionPointer<
        Option<unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32>,
    > = MemberFunctionPointer::new(Some(
        p1_1_member_function_with_object_AccumulatesCalls::add
            as unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
    ));
    let mut obj: p1_1_member_function_with_object_AccumulatesCalls =
        <p1_1_member_function_with_object_AccumulatesCalls>::default();
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_0 = 3);
                invoke_17(
                    LvalueRef::bind(&mut pmf),
                    LvalueRef::bind(&mut obj),
                    RvalueRef::bind(&mut __tmp_0),
                )
            }) == (3))
        )
    };
    assert!(((obj.total) == (3)));
    let mut derived: p1_1_member_function_with_object_InheritsAccumulator =
        <p1_1_member_function_with_object_InheritsAccumulator>::default();
    {
        temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_1 = 4);
                invoke_18(
                    LvalueRef::bind(&mut pmf),
                    LvalueRef::bind(&mut derived),
                    RvalueRef::bind(&mut __tmp_1),
                )
            }) == (4))
        )
    };
    assert!(((derived.__base.total) == (4)));
    assert!(((obj.total) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    pub total: i32,
}
impl p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    pub unsafe fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this =
            (this.as_ptr() as *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls);
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    fn default() -> Self {
        unsafe { p1_2_member_function_with_reference_wrapper_AccumulatesCalls { total: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    pub __base: p1_2_member_function_with_reference_wrapper_AccumulatesCalls,
}
impl Upcast<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>
    for p1_2_member_function_with_reference_wrapper_InheritsAccumulator
{
    unsafe fn upcast(
        __p: *mut p1_2_member_function_with_reference_wrapper_InheritsAccumulator,
    ) -> *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
        (base_ptr!(__p, __base)
            as *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls)
    }
}
impl Downcast<p1_2_member_function_with_reference_wrapper_InheritsAccumulator>
    for p1_2_member_function_with_reference_wrapper_AccumulatesCalls
{
    unsafe fn downcast(
        __p: *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls,
    ) -> *mut p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
        (derived_ptr!(
            __p,
            p1_2_member_function_with_reference_wrapper_InheritsAccumulator,
            __base
        ) as *mut p1_2_member_function_with_reference_wrapper_InheritsAccumulator)
    }
}
impl p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
    fn default() -> Self {
        unsafe {
            p1_2_member_function_with_reference_wrapper_InheritsAccumulator {
                __base: <p1_2_member_function_with_reference_wrapper_AccumulatesCalls>::default(),
            }
        }
    }
}
pub unsafe fn test_19() {
    let mut pmf: MemberFunctionPointer<
        Option<
            unsafe fn(
                LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                i32,
            ) -> i32,
        >,
    > = MemberFunctionPointer::new(Some(
        p1_2_member_function_with_reference_wrapper_AccumulatesCalls::add
            as unsafe fn(
                LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                i32,
            ) -> i32,
    ));
    let mut obj: p1_2_member_function_with_reference_wrapper_AccumulatesCalls =
        <p1_2_member_function_with_reference_wrapper_AccumulatesCalls>::default();
    {
        temporary!(__tmp_2: *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls = ZeroInitialization::zero_init());
        temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_2 = ref_20(LvalueRef::bind(&mut obj),));
                temporary!(__tmp_3 = 3);
                invoke_21(
                    LvalueRef::bind(&mut pmf),
                    RvalueRef::bind(&mut __tmp_2),
                    RvalueRef::bind(&mut __tmp_3),
                )
            }) == (3))
        )
    };
    assert!(((obj.total) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_3_member_function_with_pointer_AccumulatesCalls {
    pub total: i32,
}
impl p1_3_member_function_with_pointer_AccumulatesCalls {
    pub unsafe fn add(this: LvalueRef<Self>, mut amount: i32) -> i32 {
        let this = (this.as_ptr() as *mut p1_3_member_function_with_pointer_AccumulatesCalls);
        (*this).total += amount;
        return (*this).total;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_3_member_function_with_pointer_AccumulatesCalls {
    fn default() -> Self {
        unsafe { p1_3_member_function_with_pointer_AccumulatesCalls { total: 0 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct p1_3_member_function_with_pointer_InheritsAccumulator {
    pub __base: p1_3_member_function_with_pointer_AccumulatesCalls,
}
impl Upcast<p1_3_member_function_with_pointer_AccumulatesCalls>
    for p1_3_member_function_with_pointer_InheritsAccumulator
{
    unsafe fn upcast(
        __p: *mut p1_3_member_function_with_pointer_InheritsAccumulator,
    ) -> *mut p1_3_member_function_with_pointer_AccumulatesCalls {
        (base_ptr!(__p, __base) as *mut p1_3_member_function_with_pointer_AccumulatesCalls)
    }
}
impl Downcast<p1_3_member_function_with_pointer_InheritsAccumulator>
    for p1_3_member_function_with_pointer_AccumulatesCalls
{
    unsafe fn downcast(
        __p: *mut p1_3_member_function_with_pointer_AccumulatesCalls,
    ) -> *mut p1_3_member_function_with_pointer_InheritsAccumulator {
        (derived_ptr!(
            __p,
            p1_3_member_function_with_pointer_InheritsAccumulator,
            __base
        ) as *mut p1_3_member_function_with_pointer_InheritsAccumulator)
    }
}
impl p1_3_member_function_with_pointer_InheritsAccumulator {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for p1_3_member_function_with_pointer_InheritsAccumulator {
    fn default() -> Self {
        unsafe {
            p1_3_member_function_with_pointer_InheritsAccumulator {
                __base: <p1_3_member_function_with_pointer_AccumulatesCalls>::default(),
            }
        }
    }
}
pub unsafe fn test_22() {
    let mut pmf: MemberFunctionPointer<
        Option<
            unsafe fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32,
        >,
    > = MemberFunctionPointer::new(Some(
        p1_3_member_function_with_pointer_AccumulatesCalls::add
            as unsafe fn(LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>, i32) -> i32,
    ));
    let mut obj: p1_3_member_function_with_pointer_AccumulatesCalls =
        <p1_3_member_function_with_pointer_AccumulatesCalls>::default();
    {
        temporary!(__tmp_4: *mut p1_3_member_function_with_pointer_AccumulatesCalls = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_4 = (&mut obj as *mut p1_3_member_function_with_pointer_AccumulatesCalls)
                );
                temporary!(__tmp_5 = 3);
                invoke_23(
                    LvalueRef::bind(&mut pmf),
                    RvalueRef::bind(&mut __tmp_4),
                    RvalueRef::bind(&mut __tmp_5),
                )
            }) == (3))
        )
    };
    assert!(((obj.total) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_4_data_member_with_object_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_4_data_member_with_object_InheritsTwoInts {
    pub __base: p1_4_data_member_with_object_HasTwoInts,
}
impl Upcast<p1_4_data_member_with_object_HasTwoInts>
    for p1_4_data_member_with_object_InheritsTwoInts
{
    unsafe fn upcast(
        __p: *mut p1_4_data_member_with_object_InheritsTwoInts,
    ) -> *mut p1_4_data_member_with_object_HasTwoInts {
        (base_ptr!(__p, __base) as *mut p1_4_data_member_with_object_HasTwoInts)
    }
}
impl Downcast<p1_4_data_member_with_object_InheritsTwoInts>
    for p1_4_data_member_with_object_HasTwoInts
{
    unsafe fn downcast(
        __p: *mut p1_4_data_member_with_object_HasTwoInts,
    ) -> *mut p1_4_data_member_with_object_InheritsTwoInts {
        (derived_ptr!(__p, p1_4_data_member_with_object_InheritsTwoInts, __base)
            as *mut p1_4_data_member_with_object_InheritsTwoInts)
    }
}
pub unsafe fn test_24() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_4_data_member_with_object_HasTwoInts,
        second
    ) as isize);
    let mut obj: p1_4_data_member_with_object_HasTwoInts =
        p1_4_data_member_with_object_HasTwoInts {
            first: 3,
            second: 4,
        };
    assert!(
        ((*((invoke_25(LvalueRef::bind(&mut pm), LvalueRef::bind(&mut obj),)).as_ptr()
            as *mut i32))
            == (4))
    );
    (*((invoke_25(LvalueRef::bind(&mut pm), LvalueRef::bind(&mut obj))).as_ptr() as *mut i32)) = 5;
    assert!(((obj.second) == (5)));
    assert!(((obj.first) == (3)));
    let mut derived: p1_4_data_member_with_object_InheritsTwoInts =
        p1_4_data_member_with_object_InheritsTwoInts {
            __base: p1_4_data_member_with_object_HasTwoInts {
                first: 6,
                second: 7,
            },
        };
    assert!(
        ((*((invoke_26(LvalueRef::bind(&mut pm), LvalueRef::bind(&mut derived),)).as_ptr()
            as *mut i32))
            == (7))
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_5_data_member_with_reference_wrapper_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_5_data_member_with_reference_wrapper_InheritsTwoInts {
    pub __base: p1_5_data_member_with_reference_wrapper_HasTwoInts,
}
impl Upcast<p1_5_data_member_with_reference_wrapper_HasTwoInts>
    for p1_5_data_member_with_reference_wrapper_InheritsTwoInts
{
    unsafe fn upcast(
        __p: *mut p1_5_data_member_with_reference_wrapper_InheritsTwoInts,
    ) -> *mut p1_5_data_member_with_reference_wrapper_HasTwoInts {
        (base_ptr!(__p, __base) as *mut p1_5_data_member_with_reference_wrapper_HasTwoInts)
    }
}
impl Downcast<p1_5_data_member_with_reference_wrapper_InheritsTwoInts>
    for p1_5_data_member_with_reference_wrapper_HasTwoInts
{
    unsafe fn downcast(
        __p: *mut p1_5_data_member_with_reference_wrapper_HasTwoInts,
    ) -> *mut p1_5_data_member_with_reference_wrapper_InheritsTwoInts {
        (derived_ptr!(
            __p,
            p1_5_data_member_with_reference_wrapper_InheritsTwoInts,
            __base
        ) as *mut p1_5_data_member_with_reference_wrapper_InheritsTwoInts)
    }
}
pub unsafe fn test_27() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_5_data_member_with_reference_wrapper_HasTwoInts,
        second
    ) as isize);
    let mut obj: p1_5_data_member_with_reference_wrapper_HasTwoInts =
        p1_5_data_member_with_reference_wrapper_HasTwoInts {
            first: 3,
            second: 4,
        };
    {
        temporary!(__tmp_6: *mut p1_5_data_member_with_reference_wrapper_HasTwoInts = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                temporary!(__tmp_6 = ref_28(LvalueRef::bind(&mut obj),));
                invoke_29(LvalueRef::bind(&mut pm), RvalueRef::bind(&mut __tmp_6))
            })
            .as_ptr() as *mut i32))
                == (4))
        )
    };
    {
        temporary!(__tmp_7: *mut p1_5_data_member_with_reference_wrapper_HasTwoInts = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_7 = ref_28(LvalueRef::bind(&mut obj),));
            invoke_29(LvalueRef::bind(&mut pm), RvalueRef::bind(&mut __tmp_7))
        })
        .as_ptr() as *mut i32)) = 5
    };
    assert!(((obj.second) == (5)));
    assert!(((obj.first) == (3)));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_6_data_member_with_pointer_HasTwoInts {
    pub first: i32,
    pub second: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct p1_6_data_member_with_pointer_InheritsTwoInts {
    pub __base: p1_6_data_member_with_pointer_HasTwoInts,
}
impl Upcast<p1_6_data_member_with_pointer_HasTwoInts>
    for p1_6_data_member_with_pointer_InheritsTwoInts
{
    unsafe fn upcast(
        __p: *mut p1_6_data_member_with_pointer_InheritsTwoInts,
    ) -> *mut p1_6_data_member_with_pointer_HasTwoInts {
        (base_ptr!(__p, __base) as *mut p1_6_data_member_with_pointer_HasTwoInts)
    }
}
impl Downcast<p1_6_data_member_with_pointer_InheritsTwoInts>
    for p1_6_data_member_with_pointer_HasTwoInts
{
    unsafe fn downcast(
        __p: *mut p1_6_data_member_with_pointer_HasTwoInts,
    ) -> *mut p1_6_data_member_with_pointer_InheritsTwoInts {
        (derived_ptr!(__p, p1_6_data_member_with_pointer_InheritsTwoInts, __base)
            as *mut p1_6_data_member_with_pointer_InheritsTwoInts)
    }
}
pub unsafe fn test_30() {
    let mut pm: DataMemberPointer = DataMemberPointer::from_offset(::std::mem::offset_of!(
        p1_6_data_member_with_pointer_HasTwoInts,
        second
    ) as isize);
    let mut obj: p1_6_data_member_with_pointer_HasTwoInts =
        p1_6_data_member_with_pointer_HasTwoInts {
            first: 3,
            second: 4,
        };
    {
        temporary!(__tmp_8: *mut p1_6_data_member_with_pointer_HasTwoInts = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                temporary!(__tmp_8 = (&mut obj as *mut p1_6_data_member_with_pointer_HasTwoInts));
                invoke_31(LvalueRef::bind(&mut pm), RvalueRef::bind(&mut __tmp_8))
            })
            .as_ptr() as *mut i32))
                == (4))
        )
    };
    {
        temporary!(__tmp_9: *mut p1_6_data_member_with_pointer_HasTwoInts = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_9 = (&mut obj as *mut p1_6_data_member_with_pointer_HasTwoInts));
            invoke_31(LvalueRef::bind(&mut pm), RvalueRef::bind(&mut __tmp_9))
        })
        .as_ptr() as *mut i32)) = 5
    };
    assert!(((obj.second) == (5)));
    assert!(((obj.first) == (3)));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_16();
    test_19();
    test_22();
    test_24();
    test_27();
    test_30();
    return 0;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
}
pub unsafe fn invoke_17(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut p1_1_member_function_with_object_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_8(
        LvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_18(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >,
    >,
    args_1: LvalueRef<p1_1_member_function_with_object_InheritsAccumulator>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(LvalueRef<p1_1_member_function_with_object_AccumulatesCalls>, i32) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut p1_1_member_function_with_object_InheritsAccumulator);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_9(
        LvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_21(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<*mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let args_1 =
        (args_1.as_ptr() as *mut *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_10(
        LvalueRef::bind(f),
        RvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_23(
    f: LvalueRef<
        MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >,
    >,
    args_1: RvalueRef<*mut p1_3_member_function_with_pointer_AccumulatesCalls>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr()
        as *mut MemberFunctionPointer<
            Option<
                unsafe fn(
                    LvalueRef<p1_3_member_function_with_pointer_AccumulatesCalls>,
                    i32,
                ) -> i32,
            >,
        >);
    let args_1 = (args_1.as_ptr() as *mut *mut p1_3_member_function_with_pointer_AccumulatesCalls);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_11(
        LvalueRef::bind(f),
        RvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_25(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut p1_4_data_member_with_object_HasTwoInts);
    return LvalueRef::bind(
        ((__invoke_12(LvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_26(
    f: LvalueRef<DataMemberPointer>,
    args: LvalueRef<p1_4_data_member_with_object_InheritsTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut p1_4_data_member_with_object_InheritsTwoInts);
    return LvalueRef::bind(
        ((__invoke_13(LvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_29(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<*mut p1_5_data_member_with_reference_wrapper_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut p1_5_data_member_with_reference_wrapper_HasTwoInts);
    return LvalueRef::bind(
        ((__invoke_14(LvalueRef::bind(f), RvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_31(
    f: LvalueRef<DataMemberPointer>,
    args: RvalueRef<*mut p1_6_data_member_with_pointer_HasTwoInts>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut p1_6_data_member_with_pointer_HasTwoInts);
    return LvalueRef::bind(
        ((__invoke_15(LvalueRef::bind(f), RvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn ref_20(
    object: LvalueRef<p1_2_member_function_with_reference_wrapper_AccumulatesCalls>,
) -> *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls {
    let object =
        (object.as_ptr() as *mut p1_2_member_function_with_reference_wrapper_AccumulatesCalls);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn ref_28(
    object: LvalueRef<p1_5_data_member_with_reference_wrapper_HasTwoInts>,
) -> *mut p1_5_data_member_with_reference_wrapper_HasTwoInts {
    let object = (object.as_ptr() as *mut p1_5_data_member_with_reference_wrapper_HasTwoInts);
    return (object).bind_lvalue().as_ptr();
}
pub unsafe fn __cpp2rust_init_globals() {}
