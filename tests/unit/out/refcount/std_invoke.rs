extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __cpp2rust_invoke_memfun_ref_0(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    object: LvalueRef<Ptr<H>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({
        (f.read()).call(
            LvalueRef::bind(({ (*object.upgrade().deref()).clone() })),
            (args.read()),
        )
    });
}
pub fn __cpp2rust_invoke_memfun_deref_1(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    object: LvalueRef<Ptr<H>>,
    args: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let object = object.as_pointer();
    let args = args.as_pointer();
    return ({ (f.read()).call(LvalueRef::bind((object.read())), (args.read())) });
}
pub fn __cpp2rust_invoke_memobj_ref_2(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Ptr<H>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind(({ (*object.upgrade().deref()).clone() }).member::<i32>((f.read())));
}
pub fn __cpp2rust_invoke_memobj_ref_3(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<H>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object).member::<i32>((f.read())));
}
pub fn __cpp2rust_invoke_memobj_deref_4(
    f: RvalueRef<DataMemberPointer>,
    object: LvalueRef<Ptr<H>>,
) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let object = object.as_pointer();
    return LvalueRef::bind((object.read()).member::<i32>((f.read())));
}
pub fn __invoke_5(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<H>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_2(
                                RvalueRef::bind((f).clone()),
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
pub fn __invoke_6(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<H>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            return ({
                __cpp2rust_invoke_memfun_ref_0(
                    RvalueRef::bind((f).clone()),
                    LvalueRef::bind((args_1).clone()),
                    RvalueRef::bind((args_2).clone()),
                )
            });
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_7(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<H>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        {
            {
                return ({
                    __cpp2rust_invoke_memfun_deref_1(
                        RvalueRef::bind((f).clone()),
                        LvalueRef::bind((args_1).clone()),
                        RvalueRef::bind((args_2).clone()),
                    )
                });
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_8(f: FnPtr<fn(i32) -> i32>, args: RvalueRef<i32>) -> i32 {
    let args = args.as_pointer();
    {
        return ({ f.call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_9(f: RvalueRef<F>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ F::operator_call(LvalueRef::bind((f).clone()), (args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ (f.read()).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<H>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_deref_4(
                                RvalueRef::bind((f).clone()),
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
pub fn __invoke_12(f: RvalueRef<DataMemberPointer>, args: LvalueRef<H>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        {
            {
                {
                    return LvalueRef::bind(
                        ({
                            __cpp2rust_invoke_memobj_ref_3(
                                RvalueRef::bind((f).clone()),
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
pub fn __invoke_13(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct H {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
impl H {
    pub fn get(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        return (this.with(|__s| __s.a) + x);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct F {}
impl F {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return (x * 2);
    }
}
pub fn twice_14(mut x: i32) -> i32 {
    return (2 * x);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let h: Value<H> = Rc::new(RefCell::new(H { a: 1, b: 2 }));
    let r: Value<Ptr<H>> = Rc::new(RefCell::new((h.as_pointer()).bind_lvalue().as_pointer()));
    {
        temporary!(__tmp_0: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_0 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                        offset_of_field!(H, b) as isize
                    )))
                );
                invoke_15(
                    RvalueRef::bind(__tmp_0.as_pointer()),
                    LvalueRef::bind(r.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 2)
        )
    };
    {
        temporary!(__tmp_1: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<H >,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_1 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<H>, i32) -> i32,
                    >::new(
                        H::get
                    ))))
                );
                temporary!(__tmp_2 = Rc::new(RefCell::new(3)));
                invoke_16(
                    RvalueRef::bind(__tmp_1.as_pointer()),
                    LvalueRef::bind(r.as_pointer()),
                    RvalueRef::bind(__tmp_2.as_pointer()),
                )
            }) == 4)
        )
    };
    let p: Value<Ptr<H>> = Rc::new(RefCell::new((h.as_pointer())));
    {
        temporary!(__tmp_3: Value<MemberFunctionPointer< FnPtr<fn(LvalueRef<H >,i32 ,) -> i32 > > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(MemberFunctionPointer::new(FnPtr::<
                        fn(LvalueRef<H>, i32) -> i32,
                    >::new(
                        H::get
                    ))))
                );
                temporary!(__tmp_4 = Rc::new(RefCell::new(3)));
                invoke_17(
                    RvalueRef::bind(__tmp_3.as_pointer()),
                    LvalueRef::bind(p.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }) == 4)
        )
    };
    {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_5 = Rc::new(RefCell::new(4)));
                invoke_18(
                    FnPtr::<fn(i32) -> i32>::new(twice_14),
                    RvalueRef::bind(__tmp_5.as_pointer()),
                )
            }) == 8)
        )
    };
    {
        temporary!(__tmp_6: Value<F > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(__tmp_6 = Rc::new(RefCell::new(<F>::default())));
                temporary!(__tmp_7 = Rc::new(RefCell::new(4)));
                invoke_19(
                    RvalueRef::bind(__tmp_6.as_pointer()),
                    RvalueRef::bind(__tmp_7.as_pointer()),
                )
            }) == 8)
        )
    };
    {
        temporary!(__tmp_8: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new((FnPtr::<fn(i32) -> i32>::new(twice_14))))
                );
                temporary!(__tmp_9 = Rc::new(RefCell::new(4)));
                invoke_20(
                    RvalueRef::bind(__tmp_8.as_pointer()),
                    RvalueRef::bind(__tmp_9.as_pointer()),
                )
            }) == 8)
        )
    };
    {
        temporary!(__tmp_10: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            ((({
                temporary!(
                    __tmp_10 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                        offset_of_field!(H, a) as isize
                    )))
                );
                invoke_21(
                    RvalueRef::bind(__tmp_10.as_pointer()),
                    LvalueRef::bind(p.as_pointer()),
                )
            })
            .as_pointer()
            .read())
                == 1)
        )
    };
    {
        temporary!(__tmp_11: Value<DataMemberPointer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new(DataMemberPointer::from_offset(
                    offset_of_field!(H, a) as isize
                )))
            );
            invoke_22(
                RvalueRef::bind(__tmp_11.as_pointer()),
                LvalueRef::bind(h.as_pointer()),
            )
        })
        .as_pointer()
        .write(7)
    };
    assert!(({ (*h.borrow()).a } == 7));
    {
        temporary!(__tmp_12: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_12 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                        |mut a: i32| -> i32 {
                            {
                                return a;
                            }
                        }
                    )))
                );
                temporary!(__tmp_13 = Rc::new(RefCell::new(3)));
                invoke_23(
                    RvalueRef::bind(__tmp_12.as_pointer()),
                    RvalueRef::bind(__tmp_13.as_pointer()),
                )
            }) == 3)
        )
    };
    0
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
pub fn invoke_15(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<H>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_5(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_16(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<H>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return ({
        __invoke_6(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    });
}
pub fn invoke_17(
    f: RvalueRef<MemberFunctionPointer<FnPtr<fn(LvalueRef<H>, i32) -> i32>>>,
    args_1: LvalueRef<Ptr<H>>,
    args_2: RvalueRef<i32>,
) -> i32 {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    return ({
        __invoke_7(
            RvalueRef::bind((f).clone()),
            LvalueRef::bind((args_1).clone()),
            RvalueRef::bind((args_2).clone()),
        )
    });
}
pub fn invoke_18(f: FnPtr<fn(i32) -> i32>, args: RvalueRef<i32>) -> i32 {
    let args = args.as_pointer();
    return ({ __invoke_8((f).clone(), RvalueRef::bind((args).clone())) });
}
pub fn invoke_19(f: RvalueRef<F>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_9(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_20(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_10(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn invoke_21(f: RvalueRef<DataMemberPointer>, args: LvalueRef<Ptr<H>>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_11(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_22(f: RvalueRef<DataMemberPointer>, args: LvalueRef<H>) -> LvalueRef<i32> {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return LvalueRef::bind(
        ({
            __invoke_12(
                RvalueRef::bind((f).clone()),
                LvalueRef::bind((args).clone()),
            )
        })
        .as_pointer(),
    );
}
pub fn invoke_23(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_13(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
