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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vec_, (CxxVector<u8>), |vec_| Constructor::construct(
        (vec_),
        (
            (&mut (CxxInitializerList::new((&mut ([195_u8, 167_u8,]) as *const u8), 2)))
                .bind_parameter_object(),
        )
    ));
    let mut i: i32 = 27;
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        (c"bar.".as_ptr()),
        (0..)
            .take_while(|&i| *(c"bar.".as_ptr()).add(i) != 0)
            .count()
            + 1,
    )
    .to_vec();
    let _dtor_str = DestroyGuard::new(&raw mut str);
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
                                                        match ((match (({
                                                            {
                                                                (*libcc2rs::cerr_unsafe()).put((i));
                                                            };
                                                            {
                                                                (*libcc2rs::cerr_unsafe()).put_str(
                                                                    ::std::ffi::CStr::from_ptr(
                                                                        (c" a".as_ptr())
                                                                            as *const libc::c_char,
                                                                    )
                                                                    .to_bytes(),
                                                                );
                                                                &raw mut (*libcc2rs::cerr_unsafe())
                                                            }
                                                        }
                                                            as *mut Stream),)
                                                        {
                                                            (__tmp_1,) => {
                                                                (*__tmp_1).put(
                                                                    (*(vec_).element((0_usize))),
                                                                );
                                                                &raw mut (*__tmp_1)
                                                            }
                                                        }
                                                            as *mut Stream),)
                                                        {
                                                            (__tmp_0,) => {
                                                                (*__tmp_0).put(
                                                                    (*(vec_).element((1_usize))),
                                                                );
                                                            }
                                                        };
                                                        {
                                                            (*libcc2rs::cerr_unsafe())
                                                                .put(('o' as libc::c_char));
                                                        }
                                                    };
                                                    {
                                                        (*libcc2rs::cerr_unsafe())
                                                            .put_str(&string_bytes((&str)));
                                                    }
                                                };
                                                {
                                                    (*libcc2rs::cerr_unsafe()).endl();
                                                }
                                            };
                                            {
                                                (*libcc2rs::cerr_unsafe())
                                                    .with_flags(Stream::HEX, Stream::BASEFIELD);
                                            }
                                        };
                                        {
                                            (*libcc2rs::cerr_unsafe()).put_str(
                                                ::std::ffi::CStr::from_ptr(
                                                    (c"0x".as_ptr()) as *const libc::c_char,
                                                )
                                                .to_bytes(),
                                            );
                                        }
                                    };
                                    {
                                        (*libcc2rs::cerr_unsafe()).put((27));
                                    }
                                };
                                {
                                    (*libcc2rs::cerr_unsafe()).put_str(
                                        ::std::ffi::CStr::from_ptr(
                                            (c" a\xc3\xa7ordas?".as_ptr()) as *const libc::c_char,
                                        )
                                        .to_bytes(),
                                    );
                                }
                            };
                            {
                                (*libcc2rs::cerr_unsafe()).put(('\n' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cerr_unsafe()).put_str(
                                ::std::ffi::CStr::from_ptr(
                                    (c"Sim, 0x".as_ptr()) as *const libc::c_char,
                                )
                                .to_bytes(),
                            );
                        }
                    };
                    {
                        (*libcc2rs::cerr_unsafe()).put((i));
                    }
                };
                {
                    (*libcc2rs::cerr_unsafe()).put(('.' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cerr_unsafe()).endl();
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).with_flags(Stream::DEC, Stream::BASEFIELD);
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
                                                            (*libcc2rs::cerr_unsafe())
                                                                .put(('H' as libc::c_char));
                                                        };
                                                        {
                                                            (*libcc2rs::cerr_unsafe())
                                                                .put(('e' as libc::c_char));
                                                        }
                                                    };
                                                    {
                                                        (*libcc2rs::cerr_unsafe())
                                                            .put(('l' as libc::c_char));
                                                    }
                                                };
                                                {
                                                    (*libcc2rs::cerr_unsafe())
                                                        .put(('l' as libc::c_char));
                                                }
                                            };
                                            {
                                                (*libcc2rs::cerr_unsafe())
                                                    .put(('o' as libc::c_char));
                                            }
                                        };
                                        {
                                            (*libcc2rs::cerr_unsafe()).put((',' as libc::c_char));
                                        }
                                    };
                                    {
                                        (*libcc2rs::cerr_unsafe()).put((' ' as libc::c_char));
                                    }
                                };
                                {
                                    (*libcc2rs::cerr_unsafe()).put(('W' as libc::c_char));
                                }
                            };
                            {
                                (*libcc2rs::cerr_unsafe()).put(('o' as libc::c_char));
                            }
                        };
                        {
                            (*libcc2rs::cerr_unsafe()).put(('r' as libc::c_char));
                        }
                    };
                    {
                        (*libcc2rs::cerr_unsafe()).put(('l' as libc::c_char));
                    }
                };
                {
                    (*libcc2rs::cerr_unsafe()).put(('d' as libc::c_char));
                }
            };
            {
                (*libcc2rs::cerr_unsafe()).put(('!' as libc::c_char));
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).put(('\n' as libc::c_char));
        }
    };
    {
        match (({
            {
                let mut __tmp_3 = { (*(vec_).element((0_usize))) };
                (*libcc2rs::cerr_unsafe()).put((__tmp_3));
            };
            {
                (*libcc2rs::cerr_unsafe()).put(('\n' as libc::c_char));
                &raw mut (*libcc2rs::cerr_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_2,) => {
                (*__tmp_2).put((*(vec_).element((1_usize))));
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).put(('\n' as libc::c_char));
        }
    };
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
