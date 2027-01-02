#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut f: *mut ::libc::FILE = libc::fopen(c"c3.txt".as_ptr(), c"w".as_ptr());
    libc::fputs(c"12 ab\n34x\nlast line\n".as_ptr(), f);
    libc::fclose(f);
    libc::freopen(c"c3.txt".as_ptr(), c"r".as_ptr(), c_stdin());
    let mut n: i32 = 0_i32;
    {
        (*libcc2rs::cin_unsafe()).extract(&mut n);
    };
    let mut c: i32 = libc::getchar();
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(n);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(c);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    (*libcc2rs::cin_unsafe()).get();
    {
        (*libcc2rs::cin_unsafe()).unget();
    };
    c = libc::getchar();
    {
        match (match ({
            (*libcc2rs::cout_unsafe()).put(c as libc::c_char);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put(((*libcc2rs::cin_unsafe()).peek()) as libc::c_char);
                &raw mut (*__tmp_1)
            }
        } as *mut Stream,)
        {
            (__tmp_0,) => {
                (*__tmp_0).put((libc::getchar()) as libc::c_char);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    libc::scanf(c"%d".as_ptr() as *const libc::c_char, &mut n as *mut i32);
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        (*libcc2rs::cin_unsafe()).extract_string(&mut s);
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(n);
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        (*libcc2rs::cin_unsafe()).ignore(1, -1);
    };
    {
        (*libcc2rs::cin_unsafe()).get_line(&mut s, b'\n');
    };
    {
        match ({
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&s));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put(libc::getchar());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    (*libcc2rs::cin_unsafe()).clear(Stream::GOOD);
    {
        match ({
            let mut __tmp_4 = { (*libcc2rs::cin_unsafe()).get() };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_4);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_3,) => {
                (*__tmp_3).put((*libcc2rs::cin_unsafe()).is_eof());
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    libc::remove(c"c3.txt".as_ptr());
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
