extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static made_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn make_1(__return: Ptr<Vec<i8>>, mut s: Ptr<i8>) {
    (*made_0.with(Value::clone).borrow_mut()).prefix_inc();
    __return.write({
        let mut __bytes = (s).to_c_bytes();
        __bytes.push(0);
        __bytes
    });
    return;
}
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
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"foo.")).to_c_bytes();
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
                                                                        libcc2rs::cout().with_mut(
                                                                            |__v: &mut Stream| {
                                                                                __v.put(i)
                                                                            },
                                                                        );
                                                                    };
                                                                    {
                                                                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8 >::from_string_literal(b" a" ) )));
                                                                        libcc2rs::cout()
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
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put('o' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| {
                                                                __v.put_str(&string_bytes(
                                                                    &(*str.borrow()),
                                                                ))
                                                            },
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout()
                                                        .with_mut(|__v: &mut Stream| __v.endl());
                                                }
                                            };
                                            {
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put_c_string(
                                                    &(Ptr::<i8>::from_string_literal(b"0x")),
                                                )
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(27));
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_c_string(
                                            &(Ptr::<i8>::from_string_literal(b" a\xc3\xa7ordas?")),
                                        )
                                    });
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"Sim, 0x")))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(i));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('.' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
            }
        };
        {
            libcc2rs::cout()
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
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put('H' as i8)
                                                                },
                                                            );
                                                        };
                                                        {
                                                            libcc2rs::cout().with_mut(
                                                                |__v: &mut Stream| {
                                                                    __v.put('e' as i8)
                                                                },
                                                            );
                                                        }
                                                    };
                                                    {
                                                        libcc2rs::cout().with_mut(
                                                            |__v: &mut Stream| __v.put('l' as i8),
                                                        );
                                                    }
                                                };
                                                {
                                                    libcc2rs::cout().with_mut(
                                                        |__v: &mut Stream| __v.put('l' as i8),
                                                    );
                                                }
                                            };
                                            {
                                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                    __v.put('o' as i8)
                                                });
                                            }
                                        };
                                        {
                                            libcc2rs::cout()
                                                .with_mut(|__v: &mut Stream| __v.put(',' as i8));
                                        }
                                    };
                                    {
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                                    }
                                };
                                {
                                    libcc2rs::cout()
                                        .with_mut(|__v: &mut Stream| __v.put('W' as i8));
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('o' as i8));
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('r' as i8));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('l' as i8));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('d' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('!' as i8));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        match (
            {
                {
                    let mut __tmp_5 = { (vec_).element(0_usize).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                    libcc2rs::cout()
                }
            },
            { (vec_).element(1_usize).read() },
        ) {
            (__tmp_4, mut __tmp_6) => {
                __tmp_4.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        {
            let mut __tmp_7 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        make_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"once"))
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_7)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        let mut __tmp_8 = {
            {
                let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                {
                    make_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"alone"))
                };
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }
        };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_8)));
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
    };
    assert!(made_0.with(|rc| *rc.borrow()) == 2);
    let mut bytes: Ptr<i8> = Ptr::<i8>::from_string_literal(b"\xe9\xc3\xa9");
    let mut ubytes: Ptr<u8> = bytes.reinterpret_cast::<u8>();
    {
        {
            {
                {
                    {
                        {
                            libcc2rs::cout()
                                .with_mut(|__v: &mut Stream| __v.put_c_string(&(bytes)));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(ubytes)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('|' as i8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\xff")))
                });
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
        }
    };
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: Ptr<u8>,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u8>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<u8>>, mut object: Ptr<u8>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {
    let _ = made_0.with(|_| ());
}
