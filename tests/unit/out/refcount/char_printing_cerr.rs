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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut vec_, CxxVector<u8>, |vec_| CxxVector::construct(
        vec_,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([195_u8, 167_u8,])))).decay(),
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
                                                                                __v.put(i)
                                                                            },
                                                                        );
                                                                    };
                                                                    {
                                                                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" a" ) )));
                                                                        libcc2rs::cerr()
                                                                    }
                                                                },
                                                                { (vec_).element(0_usize).read() },
                                                            ) {
                                                                (__tmp_1, mut __tmp_2) => {
                                                                    __tmp_1.with_mut(
                                                                        |__v: &mut Stream| {
                                                                            __v.put(__tmp_2)
                                                                        },
                                                                    );
                                                                    (__tmp_1).clone()
                                                                }
                                                            },
                                                            { (vec_).element(1_usize).read() },
                                                        ) {
                                                            (__tmp_0, mut __tmp_3) => {
                                                                __tmp_0.with_mut(
                                                                    |__v: &mut Stream| {
                                                                        __v.put(__tmp_3)
                                                                    },
                                                                );
                                                            }
                                                        };
                                                        {
                                                            libcc2rs::cerr().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put('o' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cerr().with_mut(
                                                            |__v: &mut Stream| {
                                                                __v.put_str(&string_bytes(
                                                                    &(*str.borrow()),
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
                                            libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                                __v.put_c_string(
                                                    &(Ptr::<i8>::from_string_literal(b"0x")),
                                                )
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(27));
                                    }
                                };
                                {
                                    libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                        __v.put_c_string(
                                            &(Ptr::<i8>::from_string_literal(b" a\xc3\xa7ordas?")),
                                        )
                                    });
                                }
                            };
                            {
                                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                            }
                        };
                        {
                            libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"Sim, 0x")))
                            });
                        }
                    };
                    {
                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(i));
                    }
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('.' as i8));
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
                                                                    __v.put('H' as i8)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cerr().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put('e' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cerr().with_mut(
                                                            |__v: &mut Stream| __v.put('l' as i8),
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cerr().with_mut(
                                                        |__v: &mut Stream| __v.put('l' as i8),
                                                    );
                                                }
                                            };
                                            {
                                                libcc2rs::cerr().with_mut(|__v: &mut Stream| {
                                                    __v.put('o' as i8)
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cerr()
                                                .with_mut(|__v: &mut Stream| __v.put(',' as i8));
                                        }
                                    };
                                    {
                                        libcc2rs::cerr()
                                            .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                    }
                                };
                                {
                                    libcc2rs::cerr()
                                        .with_mut(|__v: &mut Stream| __v.put('W' as i8));
                                }
                            };
                            {
                                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('o' as i8));
                            }
                        };
                        {
                            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('r' as i8));
                        }
                    };
                    {
                        libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('l' as i8));
                    }
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('d' as i8));
                }
            };
            {
                libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('!' as i8));
            }
        };
        {
            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        match (
            {
                {
                    let mut __tmp_5 = { (vec_).element(0_usize).read() };
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                };
                {
                    libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    libcc2rs::cerr()
                }
            },
            { (vec_).element(1_usize).read() },
        ) {
            (__tmp_4, mut __tmp_6) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cerr().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    return 0;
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
