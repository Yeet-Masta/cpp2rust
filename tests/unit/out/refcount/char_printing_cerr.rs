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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut vec_, (CxxVector<u8>), |vec_| CxxVector::construct(
        (vec_),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            ((Rc::new(RefCell::new(Box::<[_]>::from([195_u8, 167_u8,])))).decay()),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut i: i32 = 27;
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"bar.")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_str = DestroyGuard::new(&str);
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
                                                {
                                                    {
                                                        match (
                                                            match (
                                                                {
                                                                    {
                                                                        libcc2rs::cerr().with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put((i))
                                                                            },
                                                                        );
                                                                    };
                                                                    {
                                                                        let __bytes = (Ptr::<i8 >::from_string_literal(b" a" ) ).to_c_u8_bytes();
                                                                        libcc2rs::cerr().with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put_str(
                                                                                    &__bytes,
                                                                                )
                                                                            },
                                                                        );
                                                                        libcc2rs::cerr()
                                                                    }
                                                                },
                                                                {
                                                                    ((vec_)
                                                                        .element((0_usize))
                                                                        .read())
                                                                },
                                                            ) {
                                                                (__tmp_1, mut __tmp_2) => {
                                                                    __tmp_1.with_mut(
                                                                        |__v: &mut Stream| {
                                                                            __v.put((__tmp_2))
                                                                        },
                                                                    );
                                                                    (__tmp_1).clone()
                                                                }
                                                            },
                                                            { ((vec_).element((1_usize)).read()) },
                                                        ) {
                                                            (__tmp_0, mut __tmp_3) => {
                                                                __tmp_0.with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put((__tmp_3))
                                                                    },
                                                                );
                                                            }
                                                        };
                                                        {
                                                            libcc2rs::cerr().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(('o' as i8))
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cerr().with_mut(
                                                            |__v: &mut Stream| {
                                                                __v.put_str(&string_bytes(
                                                                    (&(*str.borrow())),
                                                                ))
                                                            },
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cerr()
                                                        .with_mut(|__v: &mut Stream| __v.endl());
                                                }
                                            };
                                            {
                                                libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                                    __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                                                });
                                            }
                                        };
                                        {
                                            let __bytes = (Ptr::<i8>::from_string_literal(b"0x"))
                                                .to_c_u8_bytes();
                                            libcc2rs::cerr()
                                                .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                        }
                                    };
                                    {
                                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put((27)));
                                    }
                                };
                                {
                                    let __bytes =
                                        (Ptr::<i8>::from_string_literal(b" a\xc3\xa7ordas?"))
                                            .to_c_u8_bytes();
                                    libcc2rs::cerr()
                                        .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                }
                            };
                            {
                                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                            }
                        };
                        {
                            let __bytes =
                                (Ptr::<i8>::from_string_literal(b"Sim, 0x")).to_c_u8_bytes();
                            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        }
                    };
                    {
                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put((i)));
                    }
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('.' as i8)));
                }
            };
            {
                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.endl());
            }
        };
        {
            libcc2rs::cerr()
                .with_mut(|__v: &mut Stream| __v.with_flags(Stream::DEC, Stream::BASEFIELD));
        }
    };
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
                                                {
                                                    {
                                                        {
                                                            libcc2rs::cerr().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(('H' as i8))
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cerr().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put(('e' as i8))
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cerr().with_mut(
                                                            |__v: &mut Stream| __v.put(('l' as i8)),
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cerr().with_mut(
                                                        |__v: &mut Stream| __v.put(('l' as i8)),
                                                    );
                                                }
                                            };
                                            {
                                                libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                                    __v.put(('o' as i8))
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cerr()
                                                .with_mut(|__v: &mut Stream| __v.put((',' as i8)));
                                        }
                                    };
                                    {
                                        libcc2rs::cerr()
                                            .with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                                    }
                                };
                                {
                                    libcc2rs::cerr()
                                        .with_mut(|__v: &mut Stream| __v.put(('W' as i8)));
                                }
                            };
                            {
                                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('o' as i8)));
                            }
                        };
                        {
                            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('r' as i8)));
                        }
                    };
                    {
                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('l' as i8)));
                    }
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('d' as i8)));
                }
            };
            {
                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('!' as i8)));
            }
        };
        {
            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        match (
            {
                {
                    let mut __tmp_5 = { ((vec_).element((0_usize)).read()) };
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    libcc2rs::cerr()
                }
            },
            { ((vec_).element((1_usize)).read()) },
        ) {
            (__tmp_4, mut __tmp_6) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
            }
        };
        {
            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
