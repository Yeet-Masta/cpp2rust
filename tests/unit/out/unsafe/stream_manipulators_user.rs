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
pub struct P {
    pub x: i32,
    pub y: i32,
}
pub unsafe fn operator_shl_0(o: LvalueRef<Stream>, p: LvalueRef<Const<P>>) -> LvalueRef<Stream> {
    let o = (o.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *const P);
    return LvalueRef::bind(
        &mut (*match (({
            {
                {
                    {
                        (*o).put_str(
                            ::std::ffi::CStr::from_ptr((c"(".as_ptr()) as *const libc::c_char)
                                .to_bytes(),
                        );
                    };
                    {
                        (*o).put(((*p).x));
                    }
                };
                {
                    (*o).put_str(
                        ::std::ffi::CStr::from_ptr((c",".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                }
            };
            {
                (*o).put(((*p).y));
                &raw mut (*o)
            }
        } as *mut Stream),)
        {
            (__tmp_0,) => {
                (*__tmp_0).put_str(
                    ::std::ffi::CStr::from_ptr((c")".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &mut (*__tmp_0)
            }
        }),
    );
}
pub unsafe fn operator_shr_1(i: LvalueRef<Stream>, p: LvalueRef<P>) -> LvalueRef<Stream> {
    let i = (i.as_ptr() as *mut Stream);
    let p = (p.as_ptr() as *mut P);
    return LvalueRef::bind(
        &mut (*match (({
            (*i).extract((&mut (*p).x));
            &raw mut (*i)
        } as *mut Stream),)
        {
            (__tmp_1,) => {
                (*__tmp_1).extract((&mut (*p).y));
                &mut (*__tmp_1)
            }
        }),
    );
}
pub unsafe fn tab_2(o: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let o = (o.as_ptr() as *mut Stream);
    return LvalueRef::bind(
        &mut (*{
            (*o).put_str(
                ::std::ffi::CStr::from_ptr((c"\t".as_ptr()) as *const libc::c_char).to_bytes(),
            );
            &mut (*o)
        }),
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut s: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_7: P = ZeroInitialization::zero_init());
        match ((match (
            (match ((match ((match ((((basic_ostream_operator_LessLess_3(
                LvalueRef::bind(
                    &mut (*(({
                        let _o: *mut Stream = &mut s;
                        temporary!(__tmp_7 = P { x: 1, y: 2 });
                        operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&mut __tmp_7))
                    })
                    .as_ptr() as *mut Stream)),
                ),
                Some(tab_2 as unsafe fn(LvalueRef<Stream>) -> LvalueRef<Stream>),
            ))
            .as_ptr() as *mut Stream) as *mut Stream),)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put((SetWidth((5))));
                    &raw mut (*__tmp_6)
                }
            } as *mut Stream),)
            {
                (__tmp_5,) => {
                    (*__tmp_5).put((SetFill(('0' as libc::c_char) as i8)));
                    &raw mut (*__tmp_5)
                }
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put((42));
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream),
        ) {
            (__tmp_3,) => {
                (*__tmp_3).with_flags(Stream::HEX, Stream::BASEFIELD);
                &raw mut (*__tmp_3)
            }
        } as *mut Stream),)
        {
            (__tmp_2,) => {
                (*__tmp_2).put((255));
            }
        }
    };
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(__tmp_8 = bytes_to_string((s).contents().to_vec())))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).endl();
            }
        }
    };
    let mut i: Stream = {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_9 = std::slice::from_raw_parts(
                        (c"3 4 x".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"3 4 x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_i = DestroyGuard::new(&raw mut i);
    let mut p: P = <P>::default();
    ({
        let _i: *mut Stream = &mut i;
        operator_shr_1(LvalueRef::bind(_i), LvalueRef::bind(&mut p))
    });
    let mut r: Vec<libc::c_char> = vec![0];
    let _dtor_r = DestroyGuard::new(&raw mut r);
    {
        (i).extract_string((&mut r));
    };
    match ((match ((match ((match (((({
        let _o: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_0(LvalueRef::bind(_o), LvalueRef::bind(&p))
    })
    .as_ptr() as *mut Stream) as *mut Stream),)
    {
        (__tmp_13,) => {
            (*__tmp_13).put_str(&string_bytes((&r)));
            &raw mut (*__tmp_13)
        }
    } as *mut Stream),)
    {
        (__tmp_12,) => {
            (*__tmp_12).with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA);
            &raw mut (*__tmp_12)
        }
    } as *mut Stream),)
    {
        (__tmp_11,) => {
            (*__tmp_11).put((true));
            &raw mut (*__tmp_11)
        }
    } as *mut Stream),)
    {
        (__tmp_10,) => {
            (*__tmp_10).put(('\n' as libc::c_char));
        }
    };
    let mut bad: i32 = 0_i32;
    if (*{
        (i).extract((&mut bad));
        &mut (i)
    })
    .is_failed()
    {
        {
            (*libcc2rs::cout_unsafe()).put_str(
                ::std::ffi::CStr::from_ptr((c"eof\n".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
    }
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    let mut l: Stream = {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(&std::mem::replace(
                (&mut (*(temporary!(
                    __tmp_14 = std::slice::from_raw_parts(
                        (c"a\nb".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"a\nb".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )))),
                vec![0],
            )),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_l = DestroyGuard::new(&raw mut l);
    'loop_: while !(*{
        (l).get_line((&mut line), b'\n');
        &mut (l)
    })
    .is_failed()
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&line)));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c";".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    {
        {
            match (({
                (*libcc2rs::cout_unsafe()).with_flags(Stream::FIXED, Stream::FLOATFIELD);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_15,) => {
                    (*__tmp_15).put((SetPrecision((2))));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((1.5_f64));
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
pub unsafe fn basic_ostream_operator_LessLess_3(
    self_: LvalueRef<Stream>,
    mut f: Option<unsafe fn(LvalueRef<Stream>) -> LvalueRef<Stream>>,
) -> LvalueRef<Stream> {
    let self_ = (self_.as_ptr() as *mut Stream);
    return LvalueRef::bind((((f).unwrap()(LvalueRef::bind(self_))).as_ptr() as *mut Stream));
}
pub unsafe fn __cpp2rust_init_globals() {}
