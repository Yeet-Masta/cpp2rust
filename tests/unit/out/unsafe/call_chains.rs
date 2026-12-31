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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn operator_shl_0(
    out: LvalueRef<Stream>,
    p: LvalueRef<Const<Point>>,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *const Point);
    return LvalueRef::bind(
        &mut (*match (({
            {
                {
                    {
                        (*out).put(('(' as libc::c_char));
                    };
                    {
                        (*out).put(((*p).x));
                    }
                };
                {
                    (*out).put_str(
                        ::std::ffi::CStr::from_ptr((c", ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            };
            {
                (*out).put(((*p).y));
                &raw mut (*out)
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
pub struct Line {
    pub points: [Point; 7],
}
pub unsafe fn operator_shl_1(
    out: LvalueRef<Stream>,
    line: LvalueRef<Const<Line>>,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    let line = (line.as_ptr() as *const Line);
    {
        let __chain0: *mut Stream = &mut (*(({
            let _out: *mut Stream = &mut (*match (((({
                let _out: *mut Stream = &mut (*match (((({
                    let _out: *mut Stream = out;
                    operator_shl_0(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(&(*line).points[(0) as usize]),
                    )
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream),)
                {
                    (__tmp_2,) => {
                        (*__tmp_2).put_str(
                            ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                        &mut (*__tmp_2)
                    }
                });
                let _p: *const Point = &(*line).points[(1) as usize];
                operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(_p))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream),)
            {
                (__tmp_1,) => {
                    (*__tmp_1).put_str(
                        ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &mut (*__tmp_1)
                }
            });
            let _p: *const Point = &(*line).points[(2) as usize];
            operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(_p))
        })
        .as_ptr() as *mut Stream));
        let __chain1: *mut Stream = &mut (*(({
            let _out: *mut Stream = &mut (*match (((({
                let _out: *mut Stream = &mut (*match (((({
                    let _out: *mut Stream = &mut (*{
                        (*__chain0).put_str(
                            ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                        &mut (*__chain0)
                    });
                    operator_shl_0(
                        LvalueRef::bind(_out),
                        LvalueRef::bind(&(*line).points[(3) as usize]),
                    )
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream),)
                {
                    (__tmp_4,) => {
                        (*__tmp_4).put_str(
                            ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                        &mut (*__tmp_4)
                    }
                });
                let _p: *const Point = &(*line).points[(4) as usize];
                operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(_p))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put_str(
                        ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &mut (*__tmp_3)
                }
            });
            let _p: *const Point = &(*line).points[(5) as usize];
            operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(_p))
        })
        .as_ptr() as *mut Stream));
        return LvalueRef::bind(
            &mut (*(({
                let _out: *mut Stream = &mut (*{
                    (*__chain1).put_str(
                        ::std::ffi::CStr::from_ptr((c"->".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &mut (*__chain1)
                });
                operator_shl_0(
                    LvalueRef::bind(_out),
                    LvalueRef::bind(&(*line).points[(6) as usize]),
                )
            })
            .as_ptr() as *mut Stream)),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Builder {
    total_: i32,
    names_: Vec<libc::c_char>,
}
impl Builder {
    pub unsafe fn add(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<Builder> {
        let this = (this.as_ptr() as *mut Builder);
        (*this).total_ = ((((*this).total_) * (2)) + (n));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn name(
        this: LvalueRef<Self>,
        name: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Builder> {
        let this = (this.as_ptr() as *mut Builder);
        let name = (name.as_ptr() as *const Vec<libc::c_char>);
        {
            ((*this).names_).append_chars((*name).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn total(this: LvalueRef<Const<Self>>) -> i32 {
        let this = (this.as_ptr() as *const Builder);
        return (*this).total_;
    }
    pub unsafe fn names(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = (this.as_ptr() as *const Builder);
        return LvalueRef::bind(&(*this).names_);
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Builder>) {
        let _a0 = (_a0.as_ptr() as *mut Builder);
        (&raw mut (*this).total_).write((*_a0).total_);
        (&raw mut (*this).names_).write(std::mem::replace((&mut (*_a0).names_), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).total_).write(0);
        (&raw mut (*this).names_).write(vec![0]);
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct Logger {
    text_: Stream,
}
impl Logger {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).text_).write(Stream::from_bytes(Vec::new(), Stream::OUT));
    }
    pub unsafe fn operator_shl_2_int(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<Logger> {
        let this = (this.as_ptr() as *mut Logger);
        let value = (value.as_ptr() as *const i32);
        {
            ((*this).text_).put((*value));
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_2_char(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<libc::c_char>>,
    ) -> LvalueRef<Logger> {
        let this = (this.as_ptr() as *mut Logger);
        let value = (value.as_ptr() as *const libc::c_char);
        {
            ((*this).text_).put((*value));
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_2_chararr4arr(
        this: LvalueRef<Self>,
        value: *const [libc::c_char; 4],
    ) -> LvalueRef<Logger> {
        let this = (this.as_ptr() as *mut Logger);
        {
            ((*this).text_).put_str(
                ::std::ffi::CStr::from_ptr(((*value).as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_shl_2_double(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<f64>>,
    ) -> LvalueRef<Logger> {
        let this = (this.as_ptr() as *mut Logger);
        let value = (value.as_ptr() as *const f64);
        {
            ((*this).text_).put((*value));
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible for Logger {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Logger);
        {
            temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                match (({
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"[".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                    &raw mut (*libcc2rs::cout_unsafe())
                } as *mut Stream),)
                {
                    (__tmp_5,) => {
                        (*__tmp_5).put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_6 = bytes_to_string(((*this).text_).contents().to_vec())
                            ))),
                        ));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).text_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Noisy {
    pub id: i32,
}
impl Destructible for Noisy {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut Noisy);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(('~' as libc::c_char));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(((*this).id));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
            }
        };
    }
}
pub unsafe fn operator_shl_2(
    out: LvalueRef<Stream>,
    noisy: LvalueRef<Const<Noisy>>,
) -> LvalueRef<Stream> {
    let out = (out.as_ptr() as *mut Stream);
    let noisy = (noisy.as_ptr() as *const Noisy);
    return LvalueRef::bind(
        &mut (*match (({
            (*out).put(((*noisy).id));
            &raw mut (*out)
        } as *mut Stream),)
        {
            (__tmp_7,) => {
                (*__tmp_7).put((' ' as libc::c_char));
                &mut (*__tmp_7)
            }
        }),
    );
}
pub unsafe fn next_3(i: LvalueRef<i32>) -> i32 {
    let i = (i.as_ptr() as *mut i32);
    return (*(*i).prefix_inc());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut line: Line = Line {
        points: [
            Point { x: 0, y: 1 },
            Point { x: 2, y: 3 },
            Point { x: 4, y: 5 },
            Point { x: 6, y: 7 },
            Point { x: 8, y: 9 },
            Point { x: 10, y: 11 },
            Point { x: 12, y: 13 },
        ],
    };
    match (((({
        let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_1(LvalueRef::bind(_out), LvalueRef::bind(&line))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_8,) => {
            (*__tmp_8).put(('\n' as libc::c_char));
        }
    };
    let mut i: i32 = 0;
    {
        let __chain0: *mut Stream = {
            temporary!(__tmp_11: Point = ZeroInitialization::zero_init());
            temporary!(__tmp_12: Point = ZeroInitialization::zero_init());
            temporary!(__tmp_13: Point = ZeroInitialization::zero_init());
            &mut (*(({
                let _out: *mut Stream = &mut (*match (((({
                    let _out: *mut Stream = &mut (*match (((({
                        let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                        temporary!(
                            __tmp_11 = Point {
                                x: next_3(LvalueRef::bind(&mut i),),
                                y: 0,
                            }
                        );
                        operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_11))
                    })
                    .as_ptr()
                        as *mut Stream)
                        as *mut Stream),)
                    {
                        (__tmp_10,) => {
                            (*__tmp_10).put((' ' as libc::c_char));
                            &mut (*__tmp_10)
                        }
                    });
                    temporary!(
                        __tmp_12 = Point {
                            x: next_3(LvalueRef::bind(&mut i),),
                            y: 0,
                        }
                    );
                    operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_12))
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream),)
                {
                    (__tmp_9,) => {
                        (*__tmp_9).put((' ' as libc::c_char));
                        &mut (*__tmp_9)
                    }
                });
                temporary!(
                    __tmp_13 = Point {
                        x: next_3(LvalueRef::bind(&mut i),),
                        y: 0,
                    }
                );
                operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_13))
            })
            .as_ptr() as *mut Stream))
        };
        {
            temporary!(__tmp_17: Point = ZeroInitialization::zero_init());
            temporary!(__tmp_18: Point = ZeroInitialization::zero_init());
            temporary!(__tmp_19: Point = ZeroInitialization::zero_init());
            match (((({
                let _out: *mut Stream = &mut (*match (((({
                    let _out: *mut Stream = &mut (*match (((({
                        let _out: *mut Stream = &mut (*{
                            (*__chain0).put((' ' as libc::c_char));
                            &mut (*__chain0)
                        });
                        temporary!(
                            __tmp_17 = Point {
                                x: next_3(LvalueRef::bind(&mut i),),
                                y: 0,
                            }
                        );
                        operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_17))
                    })
                    .as_ptr()
                        as *mut Stream)
                        as *mut Stream),)
                    {
                        (__tmp_16,) => {
                            (*__tmp_16).put((' ' as libc::c_char));
                            &mut (*__tmp_16)
                        }
                    });
                    temporary!(
                        __tmp_18 = Point {
                            x: next_3(LvalueRef::bind(&mut i),),
                            y: 0,
                        }
                    );
                    operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_18))
                })
                .as_ptr() as *mut Stream)
                    as *mut Stream),)
                {
                    (__tmp_15,) => {
                        (*__tmp_15).put((' ' as libc::c_char));
                        &mut (*__tmp_15)
                    }
                });
                temporary!(
                    __tmp_19 = Point {
                        x: next_3(LvalueRef::bind(&mut i),),
                        y: 0,
                    }
                );
                operator_shl_0(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_19))
            })
            .as_ptr() as *mut Stream) as *mut Stream),)
            {
                (__tmp_14,) => {
                    (*__tmp_14).put(('\n' as libc::c_char));
                }
            }
        };
    }
    object!(builder, Builder::constructor_1());
    {
        let __chain0: *mut Builder = {
            temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ((Builder::add(
                LvalueRef::bind(
                    &raw mut (*(({
                        let __object =
                            &raw mut (*((Builder::add(LvalueRef::bind(&raw mut builder), 1))
                                .as_ptr() as *mut Builder));
                        temporary!(
                            __tmp_20 = std::slice::from_raw_parts(
                                (c"a".as_ptr()),
                                (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                            )
                            .to_vec()
                        );
                        Builder::name(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_20))
                    })
                    .as_ptr() as *mut Builder)),
                ),
                0,
            ))
            .as_ptr() as *mut Builder)
        };
        let __chain1: *mut Builder = {
            temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
            (({
                let __object = &raw mut (*((Builder::add(
                    LvalueRef::bind(
                        &raw mut (*(({
                            temporary!(
                                __tmp_21 = std::slice::from_raw_parts(
                                    (c"b".as_ptr()),
                                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                                )
                                .to_vec()
                            );
                            Builder::name(
                                LvalueRef::bind(&raw mut (*__chain0)),
                                LvalueRef::bind(&mut __tmp_21),
                            )
                        })
                        .as_ptr() as *mut Builder)),
                    ),
                    1,
                ))
                .as_ptr() as *mut Builder));
                temporary!(
                    __tmp_22 = std::slice::from_raw_parts(
                        (c"c".as_ptr()),
                        (0..).take_while(|&i| *(c"c".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                Builder::name(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_22))
            })
            .as_ptr() as *mut Builder)
        };
        {
            temporary!(__tmp_23: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ({
                let __object = &raw mut (*((Builder::add(LvalueRef::bind(&raw mut (*__chain1)), 1))
                    .as_ptr() as *mut Builder));
                temporary!(
                    __tmp_23 = std::slice::from_raw_parts(
                        (c"d".as_ptr()),
                        (0..).take_while(|&i| *(c"d".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                );
                Builder::name(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_23))
            })
        };
    }
    {
        match (({
            let mut __tmp_25 = { Builder::total(LvalueRef::bind(&raw const builder)) };
            {
                (*libcc2rs::cout_unsafe()).put((__tmp_25));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_24,) => {
                (*__tmp_24).put_str(&string_bytes(
                    (&(*((Builder::names(LvalueRef::bind(&raw const builder))).as_ptr()
                        as *const Vec<libc::c_char>))),
                ));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    if ((i) == (6)) {
        {
            let __chain0: *mut Builder = ((Builder::add(
                LvalueRef::bind(
                    &raw mut (*((Builder::add(
                        LvalueRef::bind(
                            &raw mut (*((Builder::add(LvalueRef::bind(&raw mut builder), 1))
                                .as_ptr() as *mut Builder)),
                        ),
                        1,
                    ))
                    .as_ptr() as *mut Builder)),
                ),
                1,
            ))
            .as_ptr() as *mut Builder);
            let __chain1: *mut Builder = ((Builder::add(
                LvalueRef::bind(
                    &raw mut (*((Builder::add(
                        LvalueRef::bind(
                            &raw mut (*((Builder::add(LvalueRef::bind(&raw mut (*__chain0)), 1))
                                .as_ptr() as *mut Builder)),
                        ),
                        1,
                    ))
                    .as_ptr() as *mut Builder)),
                ),
                1,
            ))
            .as_ptr() as *mut Builder);
            Builder::add(
                LvalueRef::bind(
                    &raw mut (*((Builder::add(
                        LvalueRef::bind(
                            &raw mut (*((Builder::add(LvalueRef::bind(&raw mut (*__chain1)), 1))
                                .as_ptr() as *mut Builder)),
                        ),
                        1,
                    ))
                    .as_ptr() as *mut Builder)),
                ),
                1,
            );
        }
    }
    {
        {
            let mut __tmp_26 = { Builder::total(LvalueRef::bind(&raw const builder)) };
            (*libcc2rs::cout_unsafe()).put((__tmp_26));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        temporary!(__tmp_27: Logger = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_29: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_30: libc::c_char = ZeroInitialization::zero_init());
        temporary!(__tmp_31: f64 = ZeroInitialization::zero_init());
        ({
            let __object = &raw mut (*(({
                let __object = &raw mut (*((Logger::operator_shl_2_chararr4arr(
                    LvalueRef::bind(
                        &raw mut (*(({
                            let __object = &raw mut (*(({
                                temporary!(__tmp_28 = 1);
                                Logger::operator_shl_2_int(
                                    LvalueRef::bind(
                                        &mut (*(temporary!(
                                            __tmp_27,
                                            Logger::constructor_1(&raw mut __tmp_27)
                                        ))),
                                    ),
                                    LvalueRef::bind(&mut __tmp_28),
                                )
                            })
                            .as_ptr()
                                as *mut Logger));
                            temporary!(__tmp_29 = (' ' as libc::c_char));
                            Logger::operator_shl_2_char(
                                LvalueRef::bind(__object),
                                LvalueRef::bind(&mut __tmp_29),
                            )
                        })
                        .as_ptr() as *mut Logger)),
                    ),
                    &std::mem::transmute(*b"two\0"),
                ))
                .as_ptr() as *mut Logger));
                temporary!(__tmp_30 = (' ' as libc::c_char));
                Logger::operator_shl_2_char(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_30),
                )
            })
            .as_ptr() as *mut Logger));
            temporary!(__tmp_31 = 3.5_f64);
            Logger::operator_shl_2_double(LvalueRef::bind(__object), LvalueRef::bind(&mut __tmp_31))
        })
    };
    {
        temporary!(__tmp_33: Noisy = ZeroInitialization::zero_init());
        temporary!(__tmp_34: Noisy = ZeroInitialization::zero_init());
        match (((({
            let _out: *mut Stream = &mut (*(({
                let _out: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                temporary!(__tmp_33 = Noisy { id: 1 });
                operator_shl_2(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_33))
            })
            .as_ptr() as *mut Stream));
            temporary!(__tmp_34 = Noisy { id: 2 });
            operator_shl_2(LvalueRef::bind(_out), LvalueRef::bind(&mut __tmp_34))
        })
        .as_ptr() as *mut Stream) as *mut Stream),)
        {
            (__tmp_32,) => {
                (*__tmp_32).put(('\n' as libc::c_char));
            }
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
