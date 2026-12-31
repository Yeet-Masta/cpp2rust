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
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    object: LvalueRef<*mut H>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let object = (object.as_ptr() as *mut *mut H);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind((*object)), (*args));
}
pub unsafe fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    object: LvalueRef<*mut H>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let object = (object.as_ptr() as *mut *mut H);
    let args = (args.as_ptr() as *mut i32);
    return (*f).call(LvalueRef::bind(&mut (*(*object))), (*args));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_2(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut *mut H);
    return LvalueRef::bind(&mut (*(*object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_ref_3(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut H);
    return LvalueRef::bind(&mut (*(object).wrapping_byte_offset((*f).offset()).cast::<i32>()));
}
pub unsafe fn __cpp2rust_invoke_memobj_deref_4(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let object = (object.as_ptr() as *mut *mut H);
    return LvalueRef::bind(
        &mut (*(&mut (*(*object)) as *mut H)
            .wrapping_byte_offset((*f).offset())
            .cast::<i32>()),
    );
}
pub unsafe fn __invoke_5(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut H);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_2(RvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<*mut H>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut H);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            return __cpp2rust_invoke_memfun_ref_0(
                RvalueRef::bind(f),
                LvalueRef::bind(args_1),
                RvalueRef::bind(args_2),
            );
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<*mut H>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut H);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        {
            {
                return __cpp2rust_invoke_memfun_deref_1(
                    RvalueRef::bind(f),
                    LvalueRef::bind(args_1),
                    RvalueRef::bind(args_2),
                );
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(f: Option<unsafe fn(i32) -> i32>, args: RvalueRef<i32>) -> i32 {
    let args = (args.as_ptr() as *mut i32);
    {
        return (f).unwrap()((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(f: RvalueRef<F>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut F);
    let args = (args.as_ptr() as *mut i32);
    {
        return F::operator_call(LvalueRef::bind(&raw const (*f)), (*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: RvalueRef<Option<unsafe fn(i32) -> i32>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).unwrap()((*args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut H);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_deref_4(
                            RvalueRef::bind(f),
                            LvalueRef::bind(args),
                        ))
                        .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(f: RvalueRef<DataMemberPointer>, args: LvalueRef<H>) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut H);
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ((__cpp2rust_invoke_memobj_ref_3(RvalueRef::bind(f), LvalueRef::bind(args)))
                            .as_ptr() as *mut i32),
                    );
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    {
        return (*f).call((*args));
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct H {
    pub a: i32,
    pub b: i32,
}
impl H {
    pub unsafe fn get(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *mut H);
        return (((*this).a) + (x));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct F {
    __empty: u8,
}
impl F {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = (this.as_ptr() as *const F);
        return ((x) * (2));
    }
}
pub unsafe fn twice_14(mut x: i32) -> i32 {
    return ((2) * (x));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut h: H = H { a: 1, b: 2 };
    let mut r: *mut H = (&mut h).bind_lvalue().as_ptr();
    {
        temporary!(__tmp_0: DataMemberPointer = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                temporary!(
                    __tmp_0 = DataMemberPointer::from_offset(::std::mem::offset_of!(H, b) as isize)
                );
                invoke_15(RvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut r))
            })
            .as_ptr() as *mut i32))
                == (2))
        )
    };
    {
        temporary!(__tmp_1: MemberFunctionPointer< Option<unsafe fn(LvalueRef<H >,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_2: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_1 = MemberFunctionPointer::new(Some(
                        H::get as unsafe fn(LvalueRef<H>, i32) -> i32
                    ))
                );
                temporary!(__tmp_2 = 3);
                invoke_16(
                    RvalueRef::bind(&mut __tmp_1),
                    LvalueRef::bind(&mut r),
                    RvalueRef::bind(&mut __tmp_2),
                )
            }) == (4))
        )
    };
    let mut p: *mut H = (&mut h as *mut H);
    {
        temporary!(__tmp_3: MemberFunctionPointer< Option<unsafe fn(LvalueRef<H >,i32 ,) -> i32 > > = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_3 = MemberFunctionPointer::new(Some(
                        H::get as unsafe fn(LvalueRef<H>, i32) -> i32
                    ))
                );
                temporary!(__tmp_4 = 3);
                invoke_17(
                    RvalueRef::bind(&mut __tmp_3),
                    LvalueRef::bind(&mut p),
                    RvalueRef::bind(&mut __tmp_4),
                )
            }) == (4))
        )
    };
    {
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_5 = 4);
                invoke_18(
                    Some(twice_14 as unsafe fn(i32) -> i32),
                    RvalueRef::bind(&mut __tmp_5),
                )
            }) == (8))
        )
    };
    {
        temporary!(__tmp_6: F = ZeroInitialization::zero_init());
        temporary!(__tmp_7: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_6 = <F>::default());
                temporary!(__tmp_7 = 4);
                invoke_19(RvalueRef::bind(&mut __tmp_6), RvalueRef::bind(&mut __tmp_7))
            }) == (8))
        )
    };
    {
        temporary!(__tmp_8: Option<unsafe fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_9: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(__tmp_8 = (Some(twice_14 as unsafe fn(i32) -> i32)));
                temporary!(__tmp_9 = 4);
                invoke_20(RvalueRef::bind(&mut __tmp_8), RvalueRef::bind(&mut __tmp_9))
            }) == (8))
        )
    };
    {
        temporary!(__tmp_10: DataMemberPointer = ZeroInitialization::zero_init());
        assert!(
            ((*(({
                temporary!(
                    __tmp_10 =
                        DataMemberPointer::from_offset(::std::mem::offset_of!(H, a) as isize)
                );
                invoke_21(RvalueRef::bind(&mut __tmp_10), LvalueRef::bind(&mut p))
            })
            .as_ptr() as *mut i32))
                == (1))
        )
    };
    {
        temporary!(__tmp_11: DataMemberPointer = ZeroInitialization::zero_init());
        (*(({
            temporary!(
                __tmp_11 = DataMemberPointer::from_offset(::std::mem::offset_of!(H, a) as isize)
            );
            invoke_22(RvalueRef::bind(&mut __tmp_11), LvalueRef::bind(&mut h))
        })
        .as_ptr() as *mut i32)) = 7
    };
    assert!(((h.a) == (7)));
    {
        temporary!(__tmp_12: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_13: i32 = ZeroInitialization::zero_init());
        assert!(
            (({
                temporary!(
                    __tmp_12 = FnPtr::<fn(i32) -> i32>::new(|mut a: i32| -> i32 {
                        unsafe {
                            return a;
                        }
                    })
                );
                temporary!(__tmp_13 = 3);
                invoke_23(
                    RvalueRef::bind(&mut __tmp_12),
                    RvalueRef::bind(&mut __tmp_13),
                )
            }) == (3))
        )
    };
    0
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
pub unsafe fn invoke_15(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut H);
    return LvalueRef::bind(
        ((__invoke_5(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_16(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<*mut H>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut H);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_6(
        RvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_17(
    f: RvalueRef<MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<*mut H>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut MemberFunctionPointer<Option<unsafe fn(LvalueRef<H>, i32) -> i32>>);
    let args_1 = (args_1.as_ptr() as *mut *mut H);
    let args_2 = (args_2.as_ptr() as *mut i32);
    return __invoke_7(
        RvalueRef::bind(f),
        LvalueRef::bind(args_1),
        RvalueRef::bind(args_2),
    );
}
pub unsafe fn invoke_18(f: Option<unsafe fn(i32) -> i32>, args: RvalueRef<i32>) -> i32 {
    let args = (args.as_ptr() as *mut i32);
    return __invoke_8(f, RvalueRef::bind(args));
}
pub unsafe fn invoke_19(f: RvalueRef<F>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut F);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_9(RvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_20(f: RvalueRef<Option<unsafe fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut Option<unsafe fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_10(RvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn invoke_21(
    f: RvalueRef<DataMemberPointer>,
    args: LvalueRef<*mut H>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut *mut H);
    return LvalueRef::bind(
        ((__invoke_11(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_22(f: RvalueRef<DataMemberPointer>, args: LvalueRef<H>) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut DataMemberPointer);
    let args = (args.as_ptr() as *mut H);
    return LvalueRef::bind(
        ((__invoke_12(RvalueRef::bind(f), LvalueRef::bind(args))).as_ptr() as *mut i32),
    );
}
pub unsafe fn invoke_23(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32) -> i32>);
    let args = (args.as_ptr() as *mut i32);
    return __invoke_13(RvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn __cpp2rust_init_globals() {}
