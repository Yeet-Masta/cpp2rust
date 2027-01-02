#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vec_, CxxVector<u8>, |vec_| Constructor::construct(
        vec_,
        (
            (&mut (CxxInitializerList::new(&mut ([195_u8, 167_u8,]) as *const u8, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut i: i32 = 27;
    let mut str: Vec<libc::c_char> = std::slice::from_raw_parts(
        c"bar.".as_ptr(),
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
                                                        match (match ({
                                                            {
                                                                (*libcc2rs::cerr_unsafe()).put(i);
                                                            };
                                                            {
                                                                (*libcc2rs::cerr_unsafe())
                                                                    .put_c_str(
                                                                        (c" a".as_ptr())
                                                                            as *const libc::c_char,
                                                                    );
                                                                &raw mut (*libcc2rs::cerr_unsafe())
                                                            }
                                                        }
                                                            as *mut Stream,)
                                                        {
                                                            (__tmp_1,) => {
                                                                (*__tmp_1)
                                                                    .put(*(vec_).element(0_usize));
                                                                &raw mut (*__tmp_1)
                                                            }
                                                        }
                                                            as *mut Stream,)
                                                        {
                                                            (__tmp_0,) => {
                                                                (*__tmp_0)
                                                                    .put(*(vec_).element(1_usize));
                                                            }
                                                        };
                                                        {
                                                            (*libcc2rs::cerr_unsafe())
                                                                .put('o' as libc::c_char);
                                                        }
                                                    };
                                                    {
                                                        (*libcc2rs::cerr_unsafe())
                                                            .put_str(&string_bytes(&str));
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
                                            (*libcc2rs::cerr_unsafe())
                                                .put_c_str((c"0x".as_ptr()) as *const libc::c_char);
                                        }
                                    };
                                    {
                                        (*libcc2rs::cerr_unsafe()).put(27);
                                    }
                                };
                                {
                                    (*libcc2rs::cerr_unsafe()).put_c_str(
                                        (c" a\xc3\xa7ordas?".as_ptr()) as *const libc::c_char,
                                    );
                                }
                            };
                            {
                                (*libcc2rs::cerr_unsafe()).put('\n' as libc::c_char);
                            }
                        };
                        {
                            (*libcc2rs::cerr_unsafe())
                                .put_c_str((c"Sim, 0x".as_ptr()) as *const libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cerr_unsafe()).put(i);
                    }
                };
                {
                    (*libcc2rs::cerr_unsafe()).put('.' as libc::c_char);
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
                                                                .put('H' as libc::c_char);
                                                        };
                                                        {
                                                            (*libcc2rs::cerr_unsafe())
                                                                .put('e' as libc::c_char);
                                                        }
                                                    };
                                                    {
                                                        (*libcc2rs::cerr_unsafe())
                                                            .put('l' as libc::c_char);
                                                    }
                                                };
                                                {
                                                    (*libcc2rs::cerr_unsafe())
                                                        .put('l' as libc::c_char);
                                                }
                                            };
                                            {
                                                (*libcc2rs::cerr_unsafe()).put('o' as libc::c_char);
                                            }
                                        };
                                        {
                                            (*libcc2rs::cerr_unsafe()).put(',' as libc::c_char);
                                        }
                                    };
                                    {
                                        (*libcc2rs::cerr_unsafe()).put(' ' as libc::c_char);
                                    }
                                };
                                {
                                    (*libcc2rs::cerr_unsafe()).put('W' as libc::c_char);
                                }
                            };
                            {
                                (*libcc2rs::cerr_unsafe()).put('o' as libc::c_char);
                            }
                        };
                        {
                            (*libcc2rs::cerr_unsafe()).put('r' as libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cerr_unsafe()).put('l' as libc::c_char);
                    }
                };
                {
                    (*libcc2rs::cerr_unsafe()).put('d' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cerr_unsafe()).put('!' as libc::c_char);
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        match ({
            {
                let mut __tmp_3 = { *(vec_).element(0_usize) };
                (*libcc2rs::cerr_unsafe()).put(__tmp_3);
            };
            {
                (*libcc2rs::cerr_unsafe()).put('\n' as libc::c_char);
                &raw mut (*libcc2rs::cerr_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(*(vec_).element(1_usize));
            }
        };
        {
            (*libcc2rs::cerr_unsafe()).put('\n' as libc::c_char);
        }
    };
    return 0;
}
pub unsafe fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u8 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u8>;
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u8>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub unsafe fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *const u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *mut u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<u8>>, mut object: *mut u8) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
}
pub unsafe fn __cpp2rust_init_globals() {}
