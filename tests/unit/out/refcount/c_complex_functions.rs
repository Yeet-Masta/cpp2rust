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
    let mut z: ::libcc2rs::Complex<f64> = <::libcc2rs::Complex<f64>>::default();
    (z).re = 1.5_f64;
    (z).im = 2.5_f64;
    let mut r: ::libcc2rs::Complex<f64> = libcc2rs::c_cacosh(z);
    {
        {
            {
                {
                    let mut __tmp_0 = { (r).re };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_1 = { (r).im };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut f: ::libcc2rs::Complex<f32> =
        libcc2rs::c_cexpf(::libcc2rs::Complex::new(1.5_f32, 0.5_f32));
    {
        {
            {
                {
                    let mut __tmp_2 = { (f).re };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_3 = { (f).im };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    f = libcc2rs::c_cexpf(::libcc2rs::Complex::new(1.5_f32, 0.5_f32));
    {
        {
            {
                {
                    let mut __tmp_4 = { (f).re };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_5 = { (f).im };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_5));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let mut l: ::libcc2rs::Complex<f64> =
        libcc2rs::c_cexp(::libcc2rs::Complex::new(1.5_f64, 0.5_f64));
    {
        {
            {
                {
                    let mut __tmp_6 = { (l).re };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            {
                let mut __tmp_7 = { (l).im };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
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
