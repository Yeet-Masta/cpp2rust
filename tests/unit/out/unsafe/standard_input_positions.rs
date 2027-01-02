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
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: *mut ::libc::FILE = libc::fopen(c"d6.txt".as_ptr(), c"w".as_ptr());
    libc::fputs(c"12 ab\n34x\nlast line\n".as_ptr(), f);
    libc::fclose(f);
    libc::freopen(c"d6.txt".as_ptr(), c"r".as_ptr(), c_stdin());
    let mut p: i64 = (*libcc2rs::cin_unsafe()).read_position();
    {
        {
            (*libcc2rs::cout_unsafe()).put(p);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (*libcc2rs::cin_unsafe()).seek_read(0_i64, 2);
    };
    let mut end: i64 = (*libcc2rs::cin_unsafe()).read_position();
    {
        match ({
            {
                (*libcc2rs::cout_unsafe()).put(end);
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put(libc::ftell(c_stdin()) as i64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (end) += 2_i64;
    };
    {
        (end) -= 1_i64;
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put((end) - (p));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (*libcc2rs::cin_unsafe()).seek_read(3_i64, 0);
    };
    {
        match (match ({
            let mut __tmp_3 = { ((*libcc2rs::cin_unsafe()).get()) as libc::c_char };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_3);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put((*libcc2rs::cin_unsafe()).read_position());
                &raw mut (*__tmp_2)
            }
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put((libc::getchar()) as libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        match ({
            let mut __tmp_5 = { (((*libcc2rs::cerr_unsafe()).flags()) & (Stream::UNITBUF)) != (0) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_5);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_4,) => {
                (*__tmp_4).put((((*libcc2rs::clog_unsafe()).flags()) & (Stream::UNITBUF)) != (0));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut a: libcc2rs::DivResult<i64> = libcc2rs::DivResult {
        quot: (17_i64) / (5_i64),
        rem: (17_i64) % (5_i64),
    };
    let mut b: libcc2rs::DivResult<i64> = libcc2rs::DivResult {
        quot: (-17_i64) / (5_i64),
        rem: (-17_i64) % (5_i64),
    };
    {
        {
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(a.quot);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(a.rem);
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(b.quot);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(b.rem);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    libc::remove(c"d6.txt".as_ptr());
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
