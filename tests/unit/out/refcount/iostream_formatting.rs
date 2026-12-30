extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_shl_0(o: LvalueRef<Stream>, p: LvalueRef<Const<P>>) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        {
            {
                {
                    {
                        o.with_mut(|__v: &mut Stream| __v.put(('(' as i8)));
                    };
                    {
                        let mut __tmp_0 = { p.with(|__s| __s.x) };
                        o.with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                    }
                };
                {
                    o.with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                }
            };
            {
                let mut __tmp_1 = { p.with(|__s| __s.y) };
                o.with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
            }
        };
        {
            o.with_mut(|__v: &mut Stream| __v.put((')' as i8)));
            (o).clone()
        }
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    pub y: f64,
}
pub fn operator_shr_1(i: LvalueRef<Stream>, p: LvalueRef<P>) -> LvalueRef<Stream> {
    let i = i.as_pointer();
    let p = p.as_pointer();
    let mut c: i8 = 0_i8;
    {
        {
            {
                {
                    {
                        i.with_mut(|__v: &mut Stream| __v.extract((&mut c)));
                    };
                    field!(p, x).with_mut(|__b0| {
                        i.with_mut(|__v: &mut Stream| __v.extract(__b0));
                    })
                };
                {
                    i.with_mut(|__v: &mut Stream| __v.extract((&mut c)));
                }
            };
            field!(p, y).with_mut(|__b0| {
                i.with_mut(|__v: &mut Stream| __v.extract(__b0));
            })
        };
        {
            i.with_mut(|__v: &mut Stream| __v.extract((&mut c)));
        }
    };
    return LvalueRef::bind((i).clone());
}
pub fn side_2() -> i32 {
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"[side]")).to_c_u8_bytes();
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
    };
    return 3;
}
pub fn str_3(__return: Ptr<Vec<i8>>, t: LvalueRef<Const<i32>>) {
    let t = t.const_cast();
    let o: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_o = DestroyGuard::new(&o);
    {
        let mut __tmp_2 = { (t.read()) };
        (*o.borrow_mut()).put((__tmp_2));
    };
    __return.write(bytes_to_string((*o.borrow()).contents().to_vec()));
    return;
}
pub fn str_4(__return: Ptr<Vec<i8>>, t: LvalueRef<Const<P>>) {
    let t = t.const_cast();
    let o: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_o = DestroyGuard::new(&o);
    operator_shl_0(
        LvalueRef::bind(o.as_pointer()),
        LvalueRef::bind((t).clone()),
    );
    __return.write(bytes_to_string((*o.borrow()).contents().to_vec()));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        {
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            {
                                                let __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"a "))
                                                        .to_c_u8_bytes();
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.put_str(&__bytes)
                                                });
                                            };
                                            {
                                                libcc2rs::cout()
                                                    .with_mut(|__v: &mut Stream| __v.put((1)));
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                        }
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((2.5_f64)));
                                    }
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                }
                            };
                            {
                                libcc2rs::cout()
                                    .with_mut(|__v: &mut Stream| __v.put((1_f64 / 3_f64)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1e+10_f64)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((true)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
        }
    };
    {
        {
            {
                {
                    match (
                        {
                            {
                                match (
                                    {
                                        {
                                            {
                                                {
                                                    {
                                                        {
                                                            {
                                                                libcc2rs::cout().with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.with_flags(
                                                                            Stream::HEX,
                                                                            Stream::BASEFIELD,
                                                                        )
                                                                    },
                                                                );
                                                            };
                                                            {
                                                                libcc2rs::cout().with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put((255))
                                                                    },
                                                                );
                                                            }
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put((' ' as i8))
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| {
                                                                __v.with_flags(
                                                                    Stream::SHOWBASE,
                                                                    Stream::SHOWBASE,
                                                                )
                                                            },
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put((255)),
                                                    );
                                                }
                                            };
                                            {
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.with_flags(Stream::DEC, Stream::BASEFIELD)
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.with_flags(0, Stream::SHOWBASE)
                                            });
                                            libcc2rs::cout()
                                        }
                                    },
                                    { SetWidth((5)) },
                                ) {
                                    (__tmp_4, mut __tmp_5) => {
                                        __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((7)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.with_flags(Stream::LEFT, Stream::ADJUSTFIELD)
                                });
                                libcc2rs::cout()
                            }
                        },
                        { SetWidth((4)) },
                    ) {
                        (__tmp_3, mut __tmp_6) => {
                            __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((8)));
                    }
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"|")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.with_flags(Stream::RIGHT, Stream::ADJUSTFIELD)
                });
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    {
        {
            match (
                {
                    {
                        {
                            {
                                {
                                    {
                                        match (
                                            {
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.with_flags(
                                                        Stream::FIXED,
                                                        Stream::FLOATFIELD,
                                                    )
                                                });
                                                libcc2rs::cout()
                                            },
                                            { SetPrecision((2)) },
                                        ) {
                                            (__tmp_8, mut __tmp_9) => {
                                                __tmp_8.with_mut(|__v: &mut Stream| {
                                                    __v.put((__tmp_9))
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put((3.14159_f64))
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.with_flags(Stream::SCIENTIFIC, Stream::FLOATFIELD)
                                    });
                                }
                            };
                            {
                                libcc2rs::cout()
                                    .with_mut(|__v: &mut Stream| __v.put((31415.9_f64)));
                            }
                        };
                        {
                            libcc2rs::cout()
                                .with_mut(|__v: &mut Stream| __v.with_flags(0, Stream::FLOATFIELD));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                        libcc2rs::cout()
                    }
                },
                { SetPrecision((6)) },
            ) {
                (__tmp_7, mut __tmp_10) => {
                    __tmp_7.with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2_f64)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    {
        match (
            {
                match (
                    {
                        {
                            match (
                                match (
                                    {
                                        {
                                            {
                                                {
                                                    {
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| {
                                                                __v.with_flags(
                                                                    Stream::BOOLALPHA,
                                                                    Stream::BOOLALPHA,
                                                                )
                                                            },
                                                        );
                                                    };
                                                    {
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| __v.put((true)),
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put((false)),
                                                    );
                                                }
                                            };
                                            {
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.with_flags(0, Stream::BOOLALPHA)
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put((true)));
                                            libcc2rs::cout()
                                        }
                                    },
                                    { SetFill(('*' as i8)) },
                                ) {
                                    (__tmp_14, mut __tmp_15) => {
                                        __tmp_14.with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                                        (__tmp_14).clone()
                                    }
                                },
                                { SetWidth((6)) },
                            ) {
                                (__tmp_13, mut __tmp_16) => {
                                    __tmp_13.with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((-42_i32)));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.with_flags(Stream::INTERNAL, Stream::ADJUSTFIELD)
                            });
                            libcc2rs::cout()
                        }
                    },
                    { SetWidth((6)) },
                ) {
                    (__tmp_12, mut __tmp_17) => {
                        __tmp_12.with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((-42_i32)));
                    libcc2rs::cout()
                }
            },
            { SetFill((' ' as i8)) },
        ) {
            (__tmp_11, mut __tmp_18) => {
                __tmp_11.with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let p: Value<P> = Rc::new(RefCell::new(P { x: 1, y: 2.5_f64 }));
    {
        temporary!(__tmp_21: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                ({
                    temporary!(__tmp_21 = Rc::new(RefCell::new(P { x: 3, y: 4_f64 })));
                    operator_shl_0(
                        LvalueRef::bind(
                            ({
                                operator_shl_0(
                                    LvalueRef::bind(libcc2rs::cout()),
                                    LvalueRef::bind(p.as_pointer()),
                                )
                            })
                            .as_pointer(),
                        ),
                        LvalueRef::bind(__tmp_21.as_pointer()),
                    )
                })
                .as_pointer(),
                { ({ side_2() }) },
            ) {
                (__tmp_20, mut __tmp_22) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
                    (__tmp_20).clone()
                }
            },
        ) {
            (__tmp_19,) => {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                __tmp_19.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    let mut i8: i8 = 65_i8;
    let mut u8: u8 = 66_u8;
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((i8)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((u8)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((i8 as i32)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let o: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_o = DestroyGuard::new(&o);
    operator_shl_0(
        LvalueRef::bind({
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"n=")).to_c_u8_bytes();
                    (*o.borrow_mut()).put_str(&__bytes);
                };
                {
                    (*o.borrow_mut()).put((5));
                    o.as_pointer()
                }
            }
        }),
        LvalueRef::bind(p.as_pointer()),
    );
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(bytes_to_string(
        (*o.borrow()).contents().to_vec(),
    )));
    let _dtor_s = DestroyGuard::new(&s);
    {
        match (
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*s.borrow())))));
                libcc2rs::cout()
            },
            { (((*s.borrow()).len() - 1) as u64) },
        ) {
            (__tmp_23, mut __tmp_24) => {
                __tmp_23.with_mut(|__v: &mut Stream| __v.put((__tmp_24)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        temporary!(__tmp_25: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*o.borrow_mut()).set_contents(string_bytes(
            (&(*temporary!(
                __tmp_25 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )
            .upgrade()
            .deref())),
        ))
    };
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_u8_bytes();
        (*o.borrow_mut()).put_str(&__bytes);
    };
    {
        temporary!(__tmp_28: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match ({
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_28 = Rc::new(RefCell::new(bytes_to_string(
                                    (*o.borrow()).contents().to_vec()
                                )))
                            )
                            .upgrade()
                            .deref())),
                        ))
                    });
                    libcc2rs::cout()
                },)
                {
                    (__tmp_27,) => {
                        __tmp_27.with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                (&(*temporary!(
                                    __tmp_29,
                                    ({
                                        temporary!(__tmp_30 = Rc::new(RefCell::new(12)));
                                        str_3(
                                            __tmp_29.as_pointer(),
                                            LvalueRef::bind(__tmp_30.as_pointer()),
                                        )
                                    })
                                )
                                .upgrade()
                                .deref())),
                            ))
                        });
                        (__tmp_27).clone()
                    }
                },
            ) {
                (__tmp_26,) => {
                    __tmp_26.with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_31,
                                ({
                                    temporary!(
                                        __tmp_32 = Rc::new(RefCell::new(P { x: 9, y: 8_f64 }))
                                    );
                                    str_4(
                                        __tmp_31.as_pointer(),
                                        LvalueRef::bind(__tmp_32.as_pointer()),
                                    )
                                })
                            )
                            .upgrade()
                            .deref())),
                        ))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_33 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"12 abc 3.5 (7,8.5) x")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_in_ = DestroyGuard::new(&in_);
    let mut a: i32 = 0_i32;
    let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_w = DestroyGuard::new(&w);
    let mut d: f64 = 0_f64;
    let q: Value<P> = Rc::new(RefCell::new(<P>::default()));
    let mut c: i8 = 0_i8;
    match (({
        operator_shr_1(
            LvalueRef::bind({
                {
                    {
                        {
                            (*in_.borrow_mut()).extract((&mut a));
                        };
                        {
                            (*in_.borrow_mut()).extract_string((&mut (*w.borrow_mut())));
                        }
                    };
                    {
                        (*in_.borrow_mut()).extract((&mut d));
                        in_.as_pointer()
                    }
                }
            }),
            LvalueRef::bind(q.as_pointer()),
        )
    })
    .as_pointer(),)
    {
        (__tmp_34,) => {
            __tmp_34.with_mut(|__v: &mut Stream| __v.extract((&mut c)));
        }
    };
    match (
        match (
            match (
                match (({
                    operator_shl_0(
                        LvalueRef::bind({
                            {
                                {
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((a)));
                                    };
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes((&(*w.borrow()))))
                                        });
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((d)));
                                    libcc2rs::cout()
                                }
                            }
                        }),
                        LvalueRef::bind(q.as_pointer()),
                    )
                })
                .as_pointer(),)
                {
                    (__tmp_38,) => {
                        __tmp_38.with_mut(|__v: &mut Stream| __v.put((c)));
                        (__tmp_38).clone()
                    }
                },
                { (*in_.borrow()).is_good() },
            ) {
                (__tmp_37, mut __tmp_39) => {
                    __tmp_37.with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
                    (__tmp_37).clone()
                }
            },
            { (*in_.borrow()).is_eof() },
        ) {
            (__tmp_36, mut __tmp_40) => {
                __tmp_36.with_mut(|__v: &mut Stream| __v.put((__tmp_40)));
                (__tmp_36).clone()
            }
        },
    ) {
        (__tmp_35,) => {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            __tmp_35.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let mut z: i32 = 1;
    if (*{
        (*in_.borrow_mut()).extract((&mut z));
        in_.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        {
            {
                match (
                    match (
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b"fail ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                            libcc2rs::cout()
                        },
                        { (*in_.borrow()).is_failed() },
                    ) {
                        (__tmp_42, mut __tmp_43) => {
                            __tmp_42.with_mut(|__v: &mut Stream| __v.put((__tmp_43)));
                            (__tmp_42).clone()
                        }
                    },
                    { (*in_.borrow()).is_eof() },
                ) {
                    (__tmp_41, mut __tmp_44) => {
                        __tmp_41.with_mut(|__v: &mut Stream| __v.put((__tmp_44)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((z)));
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    let ss: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_ss = DestroyGuard::new(&ss);
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"l1\nl2 a,b,c\n\nend")).to_c_u8_bytes();
        (*ss.borrow_mut()).put_str(&__bytes);
    };
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    let mut n: i32 = 0;
    'loop_: while !(*{
        (*ss.borrow_mut()).get_line((&mut (*line.borrow_mut())), b'\n');
        ss.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        {
            {
                {
                    {
                        let mut __tmp_45 = { n.postfix_inc() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_45)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((':' as i8)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*line.borrow()))))
                    });
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((';' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    let cs: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_46: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_46 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a,b,,c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())),
            ),
            ((Stream::OUT) | (Stream::IN)),
        )
    }));
    let _dtor_cs = DestroyGuard::new(&cs);
    object!(mut parts, (CxxVector<Vec<i8>>), |parts| {
        CxxVector::construct((parts), ())
    });
    'loop_: while !(*{
        (*cs.borrow_mut()).get_line((&mut (*line.borrow_mut())), (',' as i8) as u8);
        cs.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        CxxVector::push_back((&mut parts), (line.as_pointer()).bind_lvalue_const());
    }
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> = Rc::new(RefCell::new((parts).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> = Rc::new(RefCell::new((parts).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('<' as i8)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*x.upgrade().deref()))))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('>' as i8)));
                }
            };
        }
    }
    {
        {
            let mut __tmp_47 = { (((parts).size()) as u64) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_47)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
        }
    };
    let mut sum: i32 = 0;
    let mut v: i32 = 0_i32;
    let nums: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_48: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_48 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"1 2 3 4 five")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_nums = DestroyGuard::new(&nums);
    'loop_: while !(*{
        (*nums.borrow_mut()).extract((&mut v));
        nums.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        sum += v;
    }
    match (
        match (
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((sum)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                    libcc2rs::cout()
                }
            },
            { (*nums.borrow()).is_eof() },
        ) {
            (__tmp_50, mut __tmp_51) => {
                __tmp_50.with_mut(|__v: &mut Stream| __v.put((__tmp_51)));
                (__tmp_50).clone()
            }
        },
        { (*nums.borrow()).is_failed() },
    ) {
        (__tmp_49, mut __tmp_52) => {
            __tmp_49.with_mut(|__v: &mut Stream| __v.put((__tmp_52)));
        }
    };
    (*nums.borrow_mut()).clear((Stream::GOOD));
    {
        (*nums.borrow_mut()).extract_string((&mut (*w.borrow_mut())));
    };
    {
        {
            libcc2rs::cout()
                .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*w.borrow())))));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let os: Ptr<Stream> = libcc2rs::cout();
    {
        temporary!(__tmp_55: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    match ({
                        let __bytes = (Ptr::<i8>::from_string_literal(b"ref ")).to_c_u8_bytes();
                        os.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        (os).clone()
                    },)
                    {
                        (__tmp_54,) => {
                            __tmp_54.with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes(
                                    (&(*temporary!(
                                        __tmp_55 = Rc::new(RefCell::new({
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        }))
                                    )
                                    .upgrade()
                                    .deref())),
                                ))
                            });
                        }
                    };
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
                        os.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        (os).clone()
                    }
                },
                { (w.decay()) },
            ) {
                (__tmp_53, mut __tmp_56) => {
                    let __bytes = (__tmp_56).to_c_u8_bytes();
                    __tmp_53.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                }
            };
            {
                os.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    if !(*libcc2rs::cout().upgrade().deref()).is_failed() {
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"ok")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.flush());
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    {
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"err")).to_c_u8_bytes();
                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put((1)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    {
        match (
            match (
                {
                    {
                        libcc2rs::cout()
                            .with_mut(|__v: &mut Stream| __v.write_bytes(&[('x' as i8) as u8]));
                    };
                    {
                        let __bytes: Vec<u8> = (0..(3_i64) as usize)
                            .map(|__i| {
                                (Ptr::<i8>::from_string_literal(b"hello"))
                                    .offset(__i)
                                    .read() as u8
                            })
                            .collect();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.write_bytes(&__bytes));
                        libcc2rs::cout()
                    }
                },
                { (*libcc2rs::cout().upgrade().deref()).width() },
            ) {
                (__tmp_58, mut __tmp_59) => {
                    __tmp_58.with_mut(|__v: &mut Stream| __v.put((__tmp_59)));
                    (__tmp_58).clone()
                }
            },
            { (*libcc2rs::cout().upgrade().deref()).precision() },
        ) {
            (__tmp_57, mut __tmp_60) => {
                __tmp_57.with_mut(|__v: &mut Stream| __v.put((__tmp_60)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let mut f: i32 = (*libcc2rs::cout().upgrade().deref()).flags();
    {
        {
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.with_flags(Stream::HEX, Stream::BASEFIELD));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((16)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
        }
    };
    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.set_flags((f), !0));
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((16)));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    libcc2rs::cout()
        .with_mut(|__v: &mut Stream| __v.set_flags((Stream::FIXED), (Stream::FLOATFIELD)));
    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.set_precision((1_i64)));
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((2.25_f64)));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let mut np: AnyPtr = AnyPtr::default();
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_address((np).to_int()));
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    let mut big: i64 = -9000000000_i64;
    let mut ul: u64 = !0_u64;
    {
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((big)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((ul)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    0
}
pub fn __cpp2rust_init_globals() {}
