#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub unsafe fn operator_shl_0(o: LvalueRef<Stream>, p: LvalueRef<Const<P>>) -> LvalueRef<Stream> {
    let o = (o.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *const P);
    return LvalueRef::bind(
        &mut (*match (({
            {
                {
                    {
                        (*o).put(('(' as libc::c_char));
                    };
                    {
                        (*o).put(((*p).x));
                    }
                };
                {
                    (*o).put((',' as libc::c_char));
                }
            };
            {
                (*o).put(((*p).y));
                &raw mut (*o)
            }
        } as *mut Stream),)
        {
            (__tmp_0,) => {
                (*__tmp_0).put((')' as libc::c_char));
                &mut (*__tmp_0)
            }
        }),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct P {
    pub x: i32,
    pub y: f64,
}
pub unsafe fn operator_shr_1(i: LvalueRef<Stream>, p: LvalueRef<P>) -> LvalueRef<Stream> {
    let i = (i.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *mut P);
    let mut c: libc::c_char = (0 as libc::c_char);
    {
        {
            {
                {
                    {
                        (*i).extract((&mut c));
                    };
                    {
                        (*i).extract((&mut (*p).x));
                    }
                };
                {
                    (*i).extract((&mut c));
                }
            };
            {
                (*i).extract((&mut (*p).y));
            }
        };
        {
            (*i).extract((&mut c));
        }
    };
    return LvalueRef::bind(i);
}
pub unsafe fn side_2() -> i32 {
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"[side]".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
    return 3;
}
pub unsafe fn str_3(__return: *mut Vec<libc::c_char>, t: LvalueRef<Const<i32>>) {
    let t = (t.as_ptr() as *const i32);
    let mut o: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_o = DestroyGuard::new(&raw mut o);
    {
        (o).put((*t));
    };
    __return.write(bytes_to_string((o).contents().to_vec()));
    return;
}
pub unsafe fn str_4(__return: *mut Vec<libc::c_char>, t: LvalueRef<Const<P>>) {
    let t = (t.as_ptr() as *const P);
    let mut o: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_o = DestroyGuard::new(&raw mut o);
    ({
        let _o: *mut Stream = &mut o;
        operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(t))
    });
    __return.write(bytes_to_string((o).contents().to_vec()));
    return;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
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
                                                (*libcc2rs::cout_unsafe()).put_str(
                                                    ::std::ffi::CStr::from_ptr(
                                                        (c"a ".as_ptr()) as *const libc::c_char,
                                                    )
                                                    .to_bytes(),
                                                );
                                            };
                                            {
                                                (*libcc2rs::cout_unsafe()).put((1));
                                            }
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put((2.5_f64));
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put(((1_f64) / (3_f64)));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((1e+10_f64));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((true));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).endl();
        }
    };
    {
        {
            {
                {
                    match (({
                        {
                            match (({
                                {
                                    {
                                        {
                                            {
                                                {
                                                    {
                                                        (*libcc2rs::cout_unsafe()).with_flags(
                                                            Stream::HEX,
                                                            Stream::BASEFIELD,
                                                        );
                                                    };
                                                    {
                                                        (*libcc2rs::cout_unsafe()).put((255));
                                                    }
                                                };
                                                {
                                                    (*libcc2rs::cout_unsafe())
                                                        .put((' ' as libc::c_char));
                                                }
                                            };
                                            {
                                                (*libcc2rs::cout_unsafe())
                                                    .with_flags(Stream::SHOWBASE, Stream::SHOWBASE);
                                            }
                                        };
                                        {
                                            (*libcc2rs::cout_unsafe()).put((255));
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .with_flags(Stream::DEC, Stream::BASEFIELD);
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).with_flags(0, Stream::SHOWBASE);
                                    &raw mut (*libcc2rs::cout_unsafe())
                                }
                            } as *mut Stream),)
                            {
                                (__tmp_2,) => {
                                    (*__tmp_2).put((SetWidth((5))));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).put((7));
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe())
                                .with_flags(Stream::LEFT, Stream::ADJUSTFIELD);
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_1,) => {
                            (*__tmp_1).put((SetWidth((4))));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((8));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).with_flags(Stream::RIGHT, Stream::ADJUSTFIELD);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    {
        {
            match (({
                {
                    {
                        {
                            {
                                {
                                    match (({
                                        (*libcc2rs::cout_unsafe())
                                            .with_flags(Stream::FIXED, Stream::FLOATFIELD);
                                        &raw mut (*libcc2rs::cout_unsafe())
                                    } as *mut Stream),)
                                    {
                                        (__tmp_4,) => {
                                            (*__tmp_4).put((SetPrecision((2))));
                                        }
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put((3.14159_f64));
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe())
                                    .with_flags(Stream::SCIENTIFIC, Stream::FLOATFIELD);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((31415.9_f64));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).with_flags(0, Stream::FLOATFIELD);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put((SetPrecision((6))));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((2_f64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    {
        match (({
            match (({
                {
                    match ((match (({
                        {
                            {
                                {
                                    {
                                        (*libcc2rs::cout_unsafe())
                                            .with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA);
                                    };
                                    {
                                        (*libcc2rs::cout_unsafe()).put((true));
                                    }
                                };
                                {
                                    (*libcc2rs::cout_unsafe()).put((false));
                                }
                            };
                            {
                                (*libcc2rs::cout_unsafe()).with_flags(0, Stream::BOOLALPHA);
                            }
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((true));
                            &raw mut (*libcc2rs::cout_unsafe())
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_8,) => {
                            (*__tmp_8).put((SetFill(('*' as libc::c_char) as i8)));
                            &raw mut (*__tmp_8)
                        }
                    } as *mut Stream),)
                    {
                        (__tmp_7,) => {
                            (*__tmp_7).put((SetWidth((6))));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((-42_i32));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::INTERNAL, Stream::ADJUSTFIELD);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put((SetWidth((6))));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((-42_i32));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_5,) => {
                (*__tmp_5).put((SetFill((' ' as libc::c_char) as i8)));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut p: P = P { x: 1, y: 2.5_f64 };
    {
        temporary!(__tmp_11: P = ZeroInitialization::zero_init());
        match ((match (((({
            let _o: *mut Stream = &mut (*(({
                let _o: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&p))
            })
            .as_ptr() as *mut Stream));
            temporary!(__tmp_11 = P { x: 3, y: 4_f64 });
            operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&mut __tmp_11))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_10,) => {
                (*__tmp_10).put((side_2()));
                &raw mut (*__tmp_10)
            }
        } as *mut Stream),)
        {
            (__tmp_9,) => {
                (*__tmp_9).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    let mut i8: i8 = 65_i8;
    let mut u8: u8 = 66_u8;
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((i8));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((u8));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((i8 as i32));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut o: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_o = DestroyGuard::new(&raw mut o);
    ({
        let _o: *mut Stream = &mut (*match (({
            (o).put_str(
                ::std::ffi::CStr::from_ptr((c"n=".as_ptr()) as *const libc::c_char).to_bytes(),
            );
            &raw mut (o)
        } as *mut Stream),)
        {
            (__tmp_12,) => {
                (*__tmp_12).put((5));
                &mut (*__tmp_12)
            }
        });
        operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&p))
    });
    let mut s: Vec<libc::c_char> = bytes_to_string((o).contents().to_vec());
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        match (({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s)));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_13,) => {
                (*__tmp_13).put((((s).len() - 1) as u64));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        (o).set_contents(string_bytes(
            (&(*temporary!(
                __tmp_14 = std::slice::from_raw_parts(
                    (c"".as_ptr()),
                    (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            ))),
        ))
    };
    {
        (o).put_str(::std::ffi::CStr::from_ptr((c"z".as_ptr()) as *const libc::c_char).to_bytes());
    };
    {
        temporary!(__tmp_17: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_18: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: P = ZeroInitialization::zero_init());
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(__tmp_17 = bytes_to_string((o).contents().to_vec())))),
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_16,) => {
                    (*__tmp_16).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_18,
                            ({
                                temporary!(__tmp_19 = 12);
                                str_3(&raw mut __tmp_18, LvalueRef::bind(&mut __tmp_19))
                            })
                        ))),
                    ));
                    &raw mut (*__tmp_16)
                }
            } as *mut Stream),)
            {
                (__tmp_15,) => {
                    (*__tmp_15).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_20,
                            ({
                                temporary!(__tmp_21 = P { x: 9, y: 8_f64 });
                                str_4(&raw mut __tmp_20, LvalueRef::bind(&mut __tmp_21))
                            })
                        ))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    let mut in_: Stream = {
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_22 = std::slice::from_raw_parts(
                        (c"12 abc 3.5 (7,8.5) x".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"12 abc 3.5 (7,8.5) x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut a: i32 = 0_i32;
    let mut w: Vec<libc::c_char> = vec![0];
    let _dtor_w = DestroyGuard::new(&raw mut w);
    let mut d: f64 = 0_f64;
    let mut q: P = <P>::default();
    let mut c: libc::c_char = (0 as libc::c_char);
    match (((({
        let _i: *mut Stream = &mut (*match (({
            {
                (in_).extract((&mut a));
            };
            {
                (in_).extract_string((&mut w));
                &raw mut (in_)
            }
        } as *mut Stream),)
        {
            (__tmp_24,) => {
                (*__tmp_24).extract((&mut d));
                &mut (*__tmp_24)
            }
        });
        operator_shr_1(LvalueRef::bind(_i), LvalueRef::bind(&mut q))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_23,) => {
            (*__tmp_23).extract((&mut c));
        }
    };
    match ((match ((match ((match (((({
        let _o: *mut Stream = &mut (*match (({
            {
                (*libcc2rs::cout_unsafe()).put((a));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&w)));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_29,) => {
                (*__tmp_29).put((d));
                &mut (*__tmp_29)
            }
        });
        operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&q))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_28,) => {
            (*__tmp_28).put((c));
            &raw mut (*__tmp_28)
        }
    } as *mut Stream),)
    {
        (__tmp_27,) => {
            (*__tmp_27).put(((in_).is_good()));
            &raw mut (*__tmp_27)
        }
    } as *mut Stream),)
    {
        (__tmp_26,) => {
            (*__tmp_26).put(((in_).is_eof()));
            &raw mut (*__tmp_26)
        }
    } as *mut Stream),)
    {
        (__tmp_25,) => {
            (*__tmp_25).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut z: i32 = 1;
    if (*{
        (in_).extract((&mut z));
        &mut (in_)
    })
    .is_failed()
    {
        {
            {
                match ((match (({
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"fail ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_31,) => {
                        (*__tmp_31).put(((in_).is_failed()));
                        &raw mut (*__tmp_31)
                    }
                } as *mut Stream),)
                {
                    (__tmp_30,) => {
                        (*__tmp_30).put(((in_).is_eof()));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((z));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    let mut ss: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_ss = DestroyGuard::new(&raw mut ss);
    {
        (ss).put_str(
            ::std::ffi::CStr::from_ptr((c"l1\nl2 a,b,c\n\nend".as_ptr()) as *const libc::c_char)
                .to_bytes(),
        );
    };
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    let mut n: i32 = 0;
    'loop_: while !(*{
        (ss).get_line((&mut line), b'\n');
        &mut (ss)
    })
    .is_failed()
    {
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((n.postfix_inc()));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((':' as libc::c_char));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&line)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((';' as libc::c_char));
            }
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    let mut cs: Stream = {
        temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_32 = std::slice::from_raw_parts(
                        (c"a,b,,c".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"a,b,,c".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            ((Stream::OUT) | (Stream::IN)),
        )
    };
    let _dtor_cs = DestroyGuard::new(&raw mut cs);
    object!(parts, (CxxVector<Vec<libc::c_char>>), |parts| {
        Constructor::construct((parts), ())
    });
    'loop_: while !(*{
        (cs).get_line((&mut line), (',' as libc::c_char) as u8);
        &mut (cs)
    })
    .is_failed()
    {
        CxxVector::push_back((&mut parts).bind_lvalue(), (&mut line).bind_lvalue_const());
    }
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (parts).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (parts).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(('<' as libc::c_char));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&(*x))));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('>' as libc::c_char));
                }
            };
        }
    }
    {
        {
            (*libcc2rs::cout_unsafe()).put((((parts).size()) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).endl();
        }
    };
    let mut sum: i32 = 0;
    let mut v: i32 = 0_i32;
    let mut nums: Stream = {
        temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
                        (c"1 2 3 4 five".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"1 2 3 4 five".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_nums = DestroyGuard::new(&raw mut nums);
    'loop_: while !(*{
        (nums).extract((&mut v));
        &mut (nums)
    })
    .is_failed()
    {
        sum += v;
    }
    match ((match (({
        {
            (*libcc2rs::cout_unsafe()).put((sum));
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            &raw mut (*libcc2rs::cout_unsafe())
        }
    } as *mut Stream),)
    {
        (__tmp_35,) => {
            (*__tmp_35).put(((nums).is_eof()));
            &raw mut (*__tmp_35)
        }
    } as *mut Stream),)
    {
        (__tmp_34,) => {
            (*__tmp_34).put(((nums).is_failed()));
        }
    };
    (nums).clear((Stream::GOOD));
    {
        (nums).extract_string((&mut w));
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&w)));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
    {
        temporary!(__tmp_38: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                match (({
                    (*os).put_str(
                        ::std::ffi::CStr::from_ptr((c"ref ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*os)
                } as *mut Stream),)
                {
                    (__tmp_37,) => {
                        (*__tmp_37).put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_38 = std::slice::from_raw_parts(
                                    (c"s".as_ptr()),
                                    (0..).take_while(|&i| *(c"s".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            ))),
                        ));
                    }
                };
                {
                    (*os).put_str(
                        ::std::ffi::CStr::from_ptr((c" ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*os)
                }
            } as *mut Stream),)
            {
                (__tmp_36,) => {
                    (*__tmp_36).put_str(
                        ::std::ffi::CStr::from_ptr(((w).as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            };
            {
                (*os).put(('\n' as libc::c_char));
            }
        }
    };
    if !(*libcc2rs::cout_unsafe()).is_failed() {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"ok".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (*libcc2rs::cout_unsafe()).flush();
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    {
        {
            {
                (*libcc2rs::cerr_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"err".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            };
            {
                (*libcc2rs::cerr_unsafe()).put((1));
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    {
        match ((match (({
            {
                (*libcc2rs::cout_unsafe()).write_bytes(&[('x' as libc::c_char) as u8]);
            };
            {
                (*libcc2rs::cout_unsafe()).write_bytes(::std::slice::from_raw_parts(
                    (c"hello".as_ptr()) as *const u8,
                    (3_i64) as usize,
                ));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_40,) => {
                (*__tmp_40).put(((*libcc2rs::cout_unsafe()).width()));
                &raw mut (*__tmp_40)
            }
        } as *mut Stream),)
        {
            (__tmp_39,) => {
                (*__tmp_39).put(((*libcc2rs::cout_unsafe()).precision()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut f: i32 = (*libcc2rs::cout_unsafe()).flags();
    {
        {
            {
                (*libcc2rs::cout_unsafe()).with_flags(Stream::HEX, Stream::BASEFIELD);
            };
            {
                (*libcc2rs::cout_unsafe()).put((16));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
        }
    };
    (*libcc2rs::cout_unsafe()).set_flags((f), !0);
    {
        {
            (*libcc2rs::cout_unsafe()).put((16));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    (*libcc2rs::cout_unsafe()).set_flags((Stream::FIXED), (Stream::FLOATFIELD));
    (*libcc2rs::cout_unsafe()).set_precision((1_i64));
    {
        {
            (*libcc2rs::cout_unsafe()).put((2.25_f64));
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut np: *const ::libc::c_void = std::ptr::null();
    {
        {
            (*libcc2rs::cout_unsafe()).put_address((np) as usize);
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    let mut big: i64 = -9000000000_i64;
    let mut ul: u64 = !0_u64;
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((big));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((ul));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        }
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
