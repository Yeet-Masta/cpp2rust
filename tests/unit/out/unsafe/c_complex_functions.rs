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
    let mut z: ::libcc2rs::Complex<f64> = <::libcc2rs::Complex<f64>>::default();
    (z).re = 1.5_f64;
    (z).im = 2.5_f64;
    let mut r: ::libcc2rs::Complex<f64> = libcc2rs::c_cacosh(z);
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((r).re);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((r).im);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut f: ::libcc2rs::Complex<f32> =
        libcc2rs::c_cexpf(::libcc2rs::Complex::new(1.5_f32, 0.5_f32));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((f).re);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((f).im);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    f = libcc2rs::c_cexpf(::libcc2rs::Complex::new(1.5_f32, 0.5_f32));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((f).re);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((f).im);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    let mut l: ::libcc2rs::Complex<f64> =
        libcc2rs::c_cexp(::libcc2rs::Complex::new(1.5_f64, 0.5_f64));
    {
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put((l).re);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put((l).im);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
