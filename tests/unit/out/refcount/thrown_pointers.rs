extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub n: i32,
}
impl S {
    pub fn f(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, n).read();
    }
}
pub fn test_1(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["Pi"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<i32>>>("Pi") {
                let mut p: Ptr<i32> = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_2(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PKc"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<i8>>>("PKc") {
                let mut p: Ptr<i8> = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_3(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["Pv"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<AnyPtr>>("Pv") {
                let mut p: AnyPtr = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_4(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["P1S"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Ptr<S>>>("P1S") {
                let mut p: Ptr<S> = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_5(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["M1Si"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<DataMemberPointer>>("M1Si") {
                let mut p: DataMemberPointer = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_6(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["M1SFivE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught
                .get::<Ptr<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>>("M1SFivE")
            {
                let mut p: MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>> = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_7(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["PFiiE"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<FnPtr<fn(i32) -> i32>>>("PFiiE") {
                let mut p: FnPtr<fn(i32) -> i32> = __thrown.read();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((p).is_null()));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn test_8(mut name: Ptr<i8>) {
    match ::libcc2rs::catch::<()>(&["Dn"], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<AnyPtr>>("Dn") {
                let p: Value<AnyPtr> = Rc::new(RefCell::new(__thrown.read()));
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(name)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(true));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1(Ptr::<i8>::from_string_literal(b"int"))
    };
    {
        test_2(Ptr::<i8>::from_string_literal(b"char"))
    };
    {
        test_3(Ptr::<i8>::from_string_literal(b"void"))
    };
    {
        test_4(Ptr::<i8>::from_string_literal(b"S"))
    };
    {
        test_5(Ptr::<i8>::from_string_literal(b"member"))
    };
    {
        test_6(Ptr::<i8>::from_string_literal(b"method"))
    };
    {
        test_7(Ptr::<i8>::from_string_literal(b"function"))
    };
    {
        test_8(Ptr::<i8>::from_string_literal(b"nullptr"))
    };
    match ::libcc2rs::catch::<()>(&["i", "PK1S", "..."], || {
        ::libcc2rs::throw(
            Ptr::alloc(Ptr::<()>::null().to_any()),
            "std::nullptr_t",
            [
                ("Dn", |__p| Box::new(__p)),
                ("Pi", |__p| {
                    Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                }),
                ("PKc", |__p| {
                    Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                }),
                ("Pv", |__p| {
                    Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                }),
                ("P1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
                ("M1Si", |__p| {
                    Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                }),
                ("M1SFivE", |__p| {
                    Box::new(
                        Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                            MemberFunctionPointer::null(),
                        ),
                    )
                }),
                ("PFiiE", |__p| {
                    Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                        FnPtr::<fn(i32) -> i32>::null(),
                    ))
                }),
                ("PK1S", |__p| {
                    Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                }),
            ],
        );
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"int\n")))
                    });
                };
            } else if let Some(__thrown) = __caught.get::<Ptr<Ptr<S>>>("PK1S") {
                let p: Ptr<Ptr<S>> = (__thrown).clone();
                {
                    {
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"reference")))
                            });
                        };
                        {
                            let mut __tmp_0 = { !(!(p.read()).is_null()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    }
                };
            } else {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"any\n")))
                    });
                };
            }
        }
        _ => unreachable!(),
    };
    match ::libcc2rs::catch::<()>(&["Dn"], || {
        match ::libcc2rs::catch::<()>(&["P1S"], || {
            ::libcc2rs::throw(
                Ptr::alloc(Ptr::<()>::null().to_any()),
                "std::nullptr_t",
                [
                    ("Dn", |__p| Box::new(__p)),
                    ("Pi", |__p| {
                        Box::new(Ptr::<Ptr<i32>>::alloc(Ptr::<i32>::null()))
                    }),
                    ("PKc", |__p| {
                        Box::new(Ptr::<Ptr<i8>>::alloc(Ptr::<i8>::null()))
                    }),
                    ("Pv", |__p| {
                        Box::new(Ptr::<AnyPtr>::alloc(AnyPtr::default()))
                    }),
                    ("P1S", |__p| {
                        Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                    }),
                    ("M1Si", |__p| {
                        Box::new(Ptr::<DataMemberPointer>::alloc(DataMemberPointer::null()))
                    }),
                    ("M1SFivE", |__p| {
                        Box::new(
                            Ptr::<MemberFunctionPointer<FnPtr<fn(LvalueRef<S>) -> i32>>>::alloc(
                                MemberFunctionPointer::null(),
                            ),
                        )
                    }),
                    ("PFiiE", |__p| {
                        Box::new(Ptr::<FnPtr<fn(i32) -> i32>>::alloc(
                            FnPtr::<fn(i32) -> i32>::null(),
                        ))
                    }),
                    ("PK1S", |__p| {
                        Box::new(Ptr::<Ptr<S>>::alloc(Ptr::<S>::null()))
                    }),
                ],
            );
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Err(__caught) => {
                if let Some(__thrown) = __caught.get::<Ptr<Ptr<S>>>("P1S") {
                    ::libcc2rs::rethrow();
                } else {
                    unreachable!()
                }
            }
            _ => unreachable!(),
        };
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<AnyPtr>>("Dn") {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"rethrown\n")))
                    });
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    0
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
    let _ = in_place_index_0.with(|_| ());
}
