#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _mm512_mask_floor_pd_0(
    mut other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    mut a: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_roundscale_pd(
        ((other).clone()).into(),
        (mask) as _,
        ((a).clone()).into(),
        1
    )));
}
pub unsafe fn _mm512_ceil_pd_1(
    mut a: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_roundscale_pd(
        ((a).clone()).into(),
        2
    )));
}
pub static mut ints_2: std::cell::LazyCell<[i32; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 256] });
pub static mut floats_3: std::cell::LazyCell<[f32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_f32; 64] });
pub static mut doubles_4: std::cell::LazyCell<[f64; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_f64; 64] });
pub static mut mem_5: std::cell::LazyCell<[u8; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1024] });
pub unsafe fn hash_6(mut p: *const ::libc::c_void, mut n: u64) -> u64 {
    let mut b: *const u8 = (p as *const u8);
    let mut h: u64 = 1469598103934665603_u64;
    {
        let mut i: u64 = 0_u64;
        'loop_: while ((i) < (n)) {
            'for_body: {
                h ^= ((*b.offset((i) as isize)) as u64);
                h = (h).wrapping_mul((1099511628211_u64 as u64));
            }
            i.prefix_inc();
        }
    }
    return h;
}
pub unsafe fn I5_7(mut k: i32) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_0 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_1 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_1), (__tmp_0), (64_usize))
        }
        (__tmp_0)
    };
    return v;
}
pub unsafe fn I2_8(mut k: i32) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_2 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_3 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_3), (__tmp_2), (32_usize))
        }
        (__tmp_2)
    };
    return v;
}
pub unsafe fn I1_9(mut k: i32) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_4 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_5 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_5), (__tmp_4), (16_usize))
        }
        (__tmp_4)
    };
    return v;
}
pub unsafe fn F5_10(mut k: i32) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_6 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_7 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_7), (__tmp_6), (64_usize))
        }
        (__tmp_6)
    };
    return v;
}
pub unsafe fn F2_11(mut k: i32) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_8 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_9 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_9), (__tmp_8), (32_usize))
        }
        (__tmp_8)
    };
    return v;
}
pub unsafe fn F1_12(mut k: i32) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_10 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_11 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_11), (__tmp_10), (16_usize))
        }
        (__tmp_10)
    };
    return v;
}
pub unsafe fn D5_13(mut k: i32) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_12 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_13 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_13), (__tmp_12), (64_usize))
        }
        (__tmp_12)
    };
    return v;
}
pub unsafe fn D2_14(mut k: i32) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_14 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_15 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_15), (__tmp_14), (32_usize))
        }
        (__tmp_14)
    };
    return v;
}
pub unsafe fn D1_15(mut k: i32) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_16 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_17 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_17), (__tmp_16), (16_usize))
        }
        (__tmp_16)
    };
    return v;
}
pub unsafe fn init_16() {
    let mut x: u32 = 12345_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                x = ((x).wrapping_mul((1664525_u32 as u32))).wrapping_add((1013904223_u32 as u32));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(i) as usize] =
                    (((x) ^ ((x) >> (13))) as i32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))[(i) as usize] =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(i) as usize])
                        % (2000)) as f32)
                        / (16_f32));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))[(i) as usize] =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
                        [((i) + (64)) as usize])
                        % (3000)) as f64)
                        / (32_f64));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (1024)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut mem_5))[(i) as usize] =
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))
                        [((i) & (255)) as usize])
                        >> ((i) & (15))) as u8);
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn part0_17() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setzero_si512())));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_setzero_si512".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_broadcastd_epi32((I1_9(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcastd_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_broadcastq_epi64((I1_9(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcastq_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_set1_epi16(
                2590726083,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(10) as usize] as i16)
                    as _
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_set1_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_broadcastss_ps(
                (F5_10(0,)).into(),
                42678,
                (F1_12(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_broadcastss_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_set4_ps(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))[(1) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))[(2) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))[(3) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_3))[(4) as usize]) as _
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_set4_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setr4_pd(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))[(1) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))[(2) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))[(3) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_4))[(4) as usize]) as _
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_setr4_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_castps256_ps512((F2_11(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_castps256_ps512".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_int2mask(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(9) as usize]) as _
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_int2mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i32 = (::libcc2rs::simd!(_mm512_mask2int(42677)) as i32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask2int".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_zextsi128_si512((I1_9(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_zextsi128_si512".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_and_epi32(
                (I1_9(0,)).into(),
                182,
                (I1_9(2,)).into(),
                (I1_9(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_and_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_andnot_epi64(
                181,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_andnot_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_or_pd(
                (D2_14(0,)).into(),
                182,
                (D2_14(2,)).into(),
                (D2_14(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_or_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_xor_ps(
                181,
                (F1_12(1,)).into(),
                (F1_12(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_xor_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_add_pd(
                181,
                (D5_13(1,)).into(),
                (D5_13(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_add_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_mul_epi32(
                (I2_8(0,)).into(),
                182,
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_mul_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_sub_pd(
                181,
                (D2_14(1,)).into(),
                (D2_14(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_sub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_max_epu64(
                181,
                (I2_8(1,)).into(),
                (I2_8(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_max_epu64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_min_epi16(
                (I5_7(0,)).into(),
                2590726084,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_min_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_mullo_epi32(
                (I5_7(0,)).into(),
                42678,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_mullo_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_mullox_epi64(
                (I5_7(0,)).into(),
                182,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_mullox_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_sqrt_pd(
                (D1_15(0,)).into(),
                182,
                (D1_15(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_sqrt_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_maskz_rsqrt14_pd(181, (D2_14(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_rsqrt14_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_rcp14_pd((D5_13(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_rcp14_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = ({
            let _other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = D5_13(0);
            let _a: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = D5_13(2);
            _mm512_mask_floor_pd_0(_other, (182 as u8), _a)
        });
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_floor_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (_mm512_ceil_pd_1(D5_13(0)));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_ceil_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_maskz_abs_epi64(181, (I2_8(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_abs_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_div_ps(
                (F2_11(0,)).into(),
                182,
                (F2_11(2,)).into(),
                (F2_11(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_div_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_fmadd_ps(
                42677,
                (F5_10(1,)).into(),
                (F5_10(2,)).into(),
                (F5_10(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_fmadd_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmadd_ss(
                (F1_12(0,)).into(),
                (F1_12(1,)).into(),
                (F1_12(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fmadd_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_fmsub_pd(
                (D5_13(0,)).into(),
                182,
                (D5_13(2,)).into(),
                (D5_13(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_fmsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsub_pd(
                (D5_13(0,)).into(),
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask3_fmsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fnmadd_ps(
                181,
                (F1_12(1,)).into(),
                (F1_12(2,)).into(),
                (F1_12(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_fnmadd_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmadd_ps(
                (F1_12(0,)).into(),
                (F1_12(1,)).into(),
                (F1_12(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fnmadd_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fnmsub_pd(
                181,
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                (D1_15(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_fnmsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmsub_pd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fnmsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fmaddsub_pd(
                181,
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                (D1_15(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_fmaddsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmaddsub_pd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fmaddsub_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fmsubadd_pd(
                181,
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                (D1_15(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_fmsubadd_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmsubadd_ps(
                (F1_12(0,)).into(),
                (F1_12(1,)).into(),
                (F1_12(2,)).into(),
                184
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fmsubadd_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_permutex2var_epi32(
                181,
                (I2_8(1,)).into(),
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_permutex2var_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask2_permutex2var_pd(
                (D1_15(0,)).into(),
                (I1_9(1,)).into(),
                183,
                (D1_15(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask2_permutex2var_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_blend_epi16(
                2590726083,
                (I5_7(1,)).into(),
                (I5_7(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_blend_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvttpd_epi32(
                (I2_8(0,)).into(),
                182,
                (D5_13(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cvttpd_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtpd_ps((D5_13(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cvtpd_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtpslo_pd((F5_10(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cvtpslo_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtpd_pslo(
                (F5_10(0,)).into(),
                182,
                (D5_13(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cvtpd_pslo".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtph_ps((I2_8(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cvtph_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_unpackhi_epi32(
                (I5_7(0,)).into(),
                42678,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_unpackhi_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_unpacklo_pd(
                (D2_14(0,)).into(),
                182,
                (D2_14(2,)).into(),
                (D2_14(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_unpacklo_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_knot(42677)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_knot".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_rorv_epi64(
                (I5_7(0,)).into(),
                182,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_rorv_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_rolv_epi32(
                181,
                (I2_8(1,)).into(),
                (I2_8(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_rolv_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_slli_epi32((I5_7(0,)).into(), 1))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_slli_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_maskz_srli_epi32(181, (I1_9(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_srli_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_mov_epi8(
                (I1_9(0,)).into(),
                42678,
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_mov_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_movedup_pd((D5_13(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_movedup_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_getexp_ps(
                (F2_11(0,)).into(),
                182,
                (F2_11(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_getexp_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kmov(42677)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kmov".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
}
pub unsafe fn part1_18() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_sll_epi32((I5_7(0,)).into(), (I1_9(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_sll_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_sllv_epi32(
                181,
                (I2_8(1,)).into(),
                (I2_8(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_sllv_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_sra_epi16(
                181,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_sra_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_srav_epi16((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_srav_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_srl_epi32(
                181,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_srl_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_srlv_epi16(
                (I2_8(0,)).into(),
                42678,
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_srlv_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_permutevar_pd((D5_13(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_permutevar_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_scalef_pd(
                (D1_15(0,)).into(),
                182,
                (D1_15(2,)).into(),
                (D1_15(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_scalef_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_srai_epi16((I5_7(0,)).into(), 1))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_srai_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_broadcast_f64x2((D1_15(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcast_f64x2".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtsepi32_epi16(
                (I2_8(0,)).into(),
                42678,
                (I5_7(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cvtsepi32_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maskz_cvtusepi64_epi32(181, (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_cvtusepi64_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_permutexvar_pd((I5_7(0,)).into(), (D5_13(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_permutexvar_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kand(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kand".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kandn(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kandn".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kor(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kor".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i32 = (::libcc2rs::simd!(_mm512_kortestc(42677, 42678)) as i32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kortestc".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i32 = (::libcc2rs::simd!(_mm512_kortestz(42677, 42678)) as i32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kortestz".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_kortestc_mask64_u8(
            11127083800942485380,
            11127083800942485381
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kortestc_mask64_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_kortestz_mask32_u8(2590726083, 2590726084)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kortestz_mask32_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kunpackb(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kunpackb".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kxnor(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kxnor".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_kxor(42677, 42678)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kxor".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 = (::libcc2rs::simd!(_cvtu64_mask64(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(9) as usize] as u64) as _
        )) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_cvtu64_mask64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_compress_epi64(
                (I1_9(0,)).into(),
                182,
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_compress_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u32 = (::libcc2rs::simd!(_mm256_mask_test_epi8_mask(
            2590726083,
            (I2_8(1,)).into(),
            (I2_8(2,)).into()
        )) as u32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_test_epi8_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm512_testn_epi64_mask(
            (I5_7(0,)).into(),
            (I5_7(1,)).into()
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_testn_epi64_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_movehdup_ps((F5_10(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_movehdup_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_moveldup_ps((F5_10(0,)).into()))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_moveldup_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_move_sd(
                181,
                (D1_15(1,)).into(),
                (D1_15(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_move_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_expand_ps(
                (F2_11(0,)).into(),
                182,
                (F2_11(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_expand_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_set_epi16(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(9) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(10) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(11) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(12) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(13) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(14) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(15) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(16) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(17) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(18) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(19) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(20) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(21) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(22) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(23) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(24) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(25) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(26) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(27) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(28) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(29) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(30) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(31) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(32) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(33) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(34) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(35) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(36) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(37) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(38) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(39) as usize] as i16)
                    as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(40) as usize] as i16)
                    as _
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_set_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setr_epi32(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(9) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(10) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(11) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(12) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(13) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(14) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(15) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(16) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(17) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(18) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(19) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(20) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(21) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(22) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(23) as usize]) as _,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_2))[(24) as usize]) as _
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_setr_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i16 =
            (::libcc2rs::simd!(_mm256_mask_reduce_add_epi16(42677, (I2_8(1,)).into())) as i16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_reduce_add_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: f64 = (::libcc2rs::simd!(_mm512_reduce_mul_pd((D5_13(0,)).into())) as f64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_reduce_mul_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut f64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<f64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i16 =
            (::libcc2rs::simd!(_mm_mask_reduce_and_epi16(181, (I1_9(1,)).into())) as i16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_reduce_and_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i64 = (::libcc2rs::simd!(_mm512_reduce_or_epi64((I5_7(0,)).into())) as i64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_reduce_or_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u32 =
            (::libcc2rs::simd!(_mm512_mask_reduce_max_epu32(42677, (I5_7(1,)).into())) as u32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_reduce_max_epu32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i16 =
            (::libcc2rs::simd!(_mm_mask_reduce_min_epi16(181, (I1_9(1,)).into())) as i16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_reduce_min_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u32 = (::libcc2rs::simd!(_knot_mask32(2590726083)) as u32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_knot_mask32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 =
            (::libcc2rs::simd!(_kand_mask64(11127083800942485380, 11127083800942485381)) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kand_mask64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_kandn_mask8(181, 182)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kandn_mask8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u32 = (::libcc2rs::simd!(_kor_mask32(2590726083, 2590726084)) as u32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kor_mask32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 =
            (::libcc2rs::simd!(_kxnor_mask64(11127083800942485380, 11127083800942485381)) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kxnor_mask64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_kxor_mask8(181, 182)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kxor_mask8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_ktestc_mask16_u8(42677, 42678)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_ktestc_mask16_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_ktestz_mask8_u8(181, 182)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_ktestz_mask8_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 =
            (::libcc2rs::simd!(_kadd_mask64(11127083800942485380, 11127083800942485381)) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kadd_mask64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_packs_epi32((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_packs_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_packus_epi32(
                (I1_9(0,)).into(),
                182,
                (I1_9(2,)).into(),
                (I1_9(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_packus_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_adds_epi8(
                (I2_8(0,)).into(),
                2590726084,
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_adds_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_avg_epu8(
                42677,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_avg_epu8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_shuffle_epi8(
                42677,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_shuffle_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_subs_epu8(
                (I5_7(0,)).into(),
                11127083800942485381,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_subs_epu8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_mulhrs_epi16((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mulhrs_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_mulhi_epu16(
                181,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_mulhi_epu16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maddubs_epi16((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maddubs_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_madd_epi16((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_madd_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 =
            (::libcc2rs::simd!(_mm512_kunpackd(11127083800942485380, 11127083800942485381)) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kunpackd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u32 = (::libcc2rs::simd!(_mm512_kunpackw(2590726083, 2590726084)) as u32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_kunpackw".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
}
pub unsafe fn part2_19() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 = (::libcc2rs::simd!(_mm512_movepi8_mask((I5_7(0,)).into())) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_movepi8_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_movm_epi16(42677))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_movm_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_broadcastb_epi8((I1_9(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcastb_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_broadcastw_epi16((I1_9(0,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcastw_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_sad_epu8((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_sad_epu8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maskz_popcnt_epi32(42677, (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_popcnt_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 = (::libcc2rs::simd!(_mm512_mask_bitshuffle_epi64_mask(
            11127083800942485380,
            (I5_7(1,)).into(),
            (I5_7(2,)).into()
        )) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_bitshuffle_epi64_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_conflict_epi64(
                (I1_9(0,)).into(),
                182,
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_conflict_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_maskz_lzcnt_epi64(181, (I1_9(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_lzcnt_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastmb_epi64(181))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_broadcastmb_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_broadcastmw_epi32(42677))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_broadcastmw_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_dpbusd_epi32(
                (I1_9(0,)).into(),
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_dpbusd_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_dpbusds_epi32(
                181,
                (I1_9(1,)).into(),
                (I1_9(2,)).into(),
                (I1_9(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_dpbusds_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_dpwssd_epi32(
                181,
                (I2_8(1,)).into(),
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_dpwssd_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_dpwssds_epi32(
                42677,
                (I5_7(1,)).into(),
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_dpwssds_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_madd52hi_epu64(
                (I5_7(0,)).into(),
                (I5_7(1,)).into(),
                (I5_7(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_madd52hi_epu64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_madd52lo_epu64(
                (I2_8(0,)).into(),
                182,
                (I2_8(2,)).into(),
                (I2_8(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_madd52lo_epu64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_multishift_epi64_epi8(
                42677,
                (I1_9(1,)).into(),
                (I1_9(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_multishift_epi64_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_shldv_epi16(
                (I2_8(0,)).into(),
                (I2_8(1,)).into(),
                (I2_8(2,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_shldv_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_shrdv_epi64(
                (I5_7(0,)).into(),
                182,
                (I5_7(2,)).into(),
                (I5_7(3,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_shrdv_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_aesenc_epi128((I2_8(0,)).into(), (I2_8(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_aesenc_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_aesdec_epi128((I5_7(0,)).into(), (I5_7(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_aesdec_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_aesenclast_epi128(
                (I2_8(0,)).into(),
                (I2_8(1,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_aesenclast_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_aesdeclast_epi128(
                (I5_7(0,)).into(),
                (I5_7(1,)).into()
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_aesdeclast_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_gf2p8mul_epi8((I1_9(0,)).into(), (I1_9(1,)).into())),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_gf2p8mul_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_max_round_ss(
                (F1_12(0,)).into(),
                182,
                (F1_12(2,)).into(),
                (F1_12(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_max_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_min_round_pd(
                181,
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_min_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_sqrt_round_ss((F1_12(0,)).into(), (F1_12(1,)).into(), 8)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_sqrt_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_add_round_sd(
                (D1_15(0,)).into(),
                182,
                (D1_15(2,)).into(),
                (D1_15(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_add_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_sub_round_ps(
                42677,
                (F5_10(1,)).into(),
                (F5_10(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_sub_round_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mul_round_pd(
                (D5_13(0,)).into(),
                (D5_13(1,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mul_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_div_round_ss(
                (F1_12(0,)).into(),
                182,
                (F1_12(2,)).into(),
                (F1_12(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_div_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_roundscale_sd(
                181,
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_roundscale_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_roundscale_round_pd(
                (D5_13(0,)).into(),
                182,
                (D5_13(2,)).into(),
                1,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_roundscale_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fmadd_round_sd(
                (D1_15(0,)).into(),
                182,
                (D1_15(2,)).into(),
                (D1_15(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_fmadd_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmadd_round_ps(
                (F5_10(0,)).into(),
                (F5_10(1,)).into(),
                (F5_10(2,)).into(),
                42680,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask3_fmadd_round_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_fmsub_round_pd(
                (D5_13(0,)).into(),
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_fmsub_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fnmadd_round_ss(
                (F1_12(0,)).into(),
                182,
                (F1_12(2,)).into(),
                (F1_12(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_fnmadd_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmadd_round_ss(
                (F1_12(0,)).into(),
                (F1_12(1,)).into(),
                (F1_12(2,)).into(),
                184,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fnmadd_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_fnmsub_round_sd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_fnmsub_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_fmaddsub_round_ps(
                (F5_10(0,)).into(),
                42678,
                (F5_10(2,)).into(),
                (F5_10(3,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_fmaddsub_round_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmaddsub_round_ps(
                (F5_10(0,)).into(),
                (F5_10(1,)).into(),
                (F5_10(2,)).into(),
                42680,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask3_fmaddsub_round_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_fmsubadd_round_pd(
                (D5_13(0,)).into(),
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_fmsubadd_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsub_round_ps(
                (F5_10(0,)).into(),
                (F5_10(1,)).into(),
                (F5_10(2,)).into(),
                42680,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask3_fmsub_round_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsubadd_round_pd(
                (D5_13(0,)).into(),
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                184,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask3_fmsubadd_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmsub_round_sd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                (D1_15(2,)).into(),
                184,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask3_fnmsub_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_alignr_epi64((I1_9(0,)).into(), (I1_9(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_alignr_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_maskz_extracti32x4_epi32(181, (I2_8(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_extracti32x4_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_cmp_round_ps_mask(
            (F5_10(0,)).into(),
            (F5_10(1,)).into(),
            1,
            8
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cmp_round_ps_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm256_mask_cmp_epu64_mask(
            181,
            (I2_8(1,)).into(),
            (I2_8(2,)).into(),
            1
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_cmp_epu64_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm256_cmpeq_epi16_mask(
            (I2_8(0,)).into(),
            (I2_8(1,)).into()
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_cmpeq_epi16_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_mask_cmplt_ps_mask(
            42677,
            (F5_10(1,)).into(),
            (F5_10(2,)).into()
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cmplt_ps_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm512_cmple_epi64_mask(
            (I5_7(0,)).into(),
            (I5_7(1,)).into()
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cmple_epi64_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm512_mask_cmpunord_pd_mask(
            181,
            (D5_13(1,)).into(),
            (D5_13(2,)).into()
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cmpunord_pd_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm256_cmpneq_epi64_mask(
            (I2_8(0,)).into(),
            (I2_8(1,)).into()
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_cmpneq_epi64_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_mask_cmpnlt_ps_mask(
            42677,
            (F5_10(1,)).into(),
            (F5_10(2,)).into()
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cmpnlt_ps_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm512_cmpnle_ps_mask(
            (F5_10(0,)).into(),
            (F5_10(1,)).into()
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cmpnle_ps_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_mm512_mask_cmpord_pd_mask(
            181,
            (D5_13(1,)).into(),
            (D5_13(2,)).into()
        )) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cmpord_pd_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtt_roundpd_epu32(
                (I2_8(0,)).into(),
                182,
                (D5_13(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cvtt_roundpd_epu32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maskz_cvt_roundpd_epi64(181, (D5_13(1,)).into(), 8)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_cvt_roundpd_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
}
pub unsafe fn part3_20() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_cvt_roundps_ph((F5_10(0,)).into(), 8)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cvt_roundps_ph".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvt_roundph_ps(
                (F5_10(0,)).into(),
                42678,
                (I2_8(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_cvt_roundph_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 =
            (::libcc2rs::simd!(_mm512_cmpge_epu8_mask((I5_7(0,)).into(), (I5_7(1,)).into()))
                as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_cmpge_epu8_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (::libcc2rs::simd!(_mm_mask_cmpgt_epi8_mask(
            42677,
            (I1_9(1,)).into(),
            (I1_9(2,)).into()
        )) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_cmpgt_epi8_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_rol_epi32(
                (I2_8(0,)).into(),
                182,
                (I2_8(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_mask_rol_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_maskz_ror_epi64(181, (I2_8(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_ror_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_fixupimm_round_sd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                (I1_9(2,)).into(),
                1,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_fixupimm_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fixupimm_pd(
                (D1_15(0,)).into(),
                182,
                (D1_15(2,)).into(),
                (I1_9(3,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_fixupimm_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maskz_getexp_round_pd(181, (D5_13(1,)).into(), 8)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_getexp_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_getmant_round_ss(
                (F1_12(0,)).into(),
                (F1_12(1,)).into(),
                1,
                0,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_getmant_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_getmant_ps(
                (F5_10(0,)).into(),
                42678,
                (F5_10(2,)).into(),
                1,
                0
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_getmant_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: i32 = (::libcc2rs::simd!(_mm_comi_round_ss(
            (F1_12(0,)).into(),
            (F1_12(1,)).into(),
            1,
            8
        )) as i32);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_comi_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut i32) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<i32>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_ternarylogic_epi64(
                (I1_9(0,)).into(),
                (I1_9(1,)).into(),
                (I1_9(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_ternarylogic_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_maskz_permute_pd(181, (D1_15(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_permute_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_scalef_round_pd(
                181,
                (D5_13(1,)).into(),
                (D5_13(2,)).into(),
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_scalef_round_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm256_inserti64x2((I2_8(0,)).into(), (I1_9(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_inserti64x2".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_permutex_epi64(
                (I5_7(0,)).into(),
                182,
                (I5_7(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_permutex_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (::libcc2rs::simd!(_kshiftli_mask8(181, 1)) as u8);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kshiftli_mask8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u64 = (::libcc2rs::simd!(_kshiftri_mask64(11127083800942485380, 1)) as u64);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kshiftri_mask64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u64) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u64>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_shufflehi_epi16((I5_7(0,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_shufflehi_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_shufflelo_epi16((I5_7(0,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_shufflelo_epi16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_bslli_epi128((I5_7(0,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_bslli_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_bsrli_epi128((I5_7(0,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_bsrli_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_dbsad_epu8(
                42677,
                (I2_8(1,)).into(),
                (I2_8(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_dbsad_epu8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_range_pd((D1_15(0,)).into(), (D1_15(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_range_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_range_round_ss(
                (F1_12(0,)).into(),
                182,
                (F1_12(2,)).into(),
                (F1_12(3,)).into(),
                1,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mask_range_round_ss".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_maskz_reduce_pd(181, (D5_13(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_reduce_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_reduce_round_sd(
                (D1_15(0,)).into(),
                (D1_15(1,)).into(),
                1,
                8
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_reduce_round_sd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 =
            (::libcc2rs::simd!(_mm512_mask_fpclass_ps_mask(42677, (F5_10(1,)).into(), 1)) as u16);
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_fpclass_ps_mask".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_shldi_epi32(
                42677,
                (I5_7(1,)).into(),
                (I5_7(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_shldi_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_shrdi_epi64((I1_9(0,)).into(), (I1_9(1,)).into(), 1)),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_shrdi_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_clmulepi64_epi128(
                (I5_7(0,)).into(),
                (I5_7(1,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_clmulepi64_epi128".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_gf2p8affineinv_epi64_epi8(
                2590726083,
                (I2_8(1,)).into(),
                (I2_8(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm256_maskz_gf2p8affineinv_epi64_epi8"
                .as_ptr()
                .cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_gf2p8affine_epi64_epi8(
                42677,
                (I1_9(1,)).into(),
                (I1_9(2,)).into(),
                1
            ))));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_gf2p8affine_epi64_epi8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_6(_p, _n)
            }),
        );
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    if !((((::std::arch::is_x86_feature_detected!("avx512f") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512bw") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512cd") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512dq") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512vl") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512vbmi") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512vbmi2") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512bitalg") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512vnni") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512vpopcntdq") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("avx512ifma") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("gfni") as bool) as i32) != 0)
        && (((::std::arch::is_x86_feature_detected!("vpclmulqdq") as bool) as i32) != 0))
    {
        libc::puts(((c"no AVX-512".as_ptr().cast_mut()).cast_const()));
        return 0;
    }
    init_16();
    part0_17();
    part1_18();
    part2_19();
    part3_20();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ints_2);
    std::cell::LazyCell::force(&*&raw const floats_3);
    std::cell::LazyCell::force(&*&raw const doubles_4);
    std::cell::LazyCell::force(&*&raw const mem_5);
}
