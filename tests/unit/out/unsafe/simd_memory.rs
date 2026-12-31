#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _mm_load_pd_0(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_0 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_1 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_0)
    };
    return result;
}
pub unsafe fn _mm_loadu_pd_1(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_2 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_3 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_3),
                (__tmp_2),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_2)
    };
    return result;
}
pub unsafe fn _mm_load1_pd_2(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd((*p) as _)));
}
pub unsafe fn _mm_loadr_pd_3(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_pd(
        (*p.offset((0) as isize)) as _,
        (*p.offset((1) as isize)) as _
    )));
}
pub unsafe fn _mm_load_sd_4(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_sd((*p) as _)));
}
pub unsafe fn _mm_loadh_pd_5(
    mut a: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    a.lanes[(1) as usize] = (*p);
    return a;
}
pub unsafe fn _mm_loadl_pd_6(
    mut a: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    a.lanes[(0) as usize] = (*p);
    return a;
}
pub unsafe fn _mm_store_sd_7(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p) = value.lanes[(0) as usize];
}
pub unsafe fn _mm_storel_pd_8(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p) = value.lanes[(0) as usize];
}
pub unsafe fn _mm_storeh_pd_9(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p) = value.lanes[(1) as usize];
}
pub unsafe fn _mm_store_pd_10(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_4 = { (p as *mut ::libc::c_void) };
        let mut __tmp_5 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_5),
                (__tmp_4),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_4)
    };
}
pub unsafe fn _mm_storeu_pd_11(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_6 = { (p as *mut ::libc::c_void) };
        let mut __tmp_7 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_7),
                (__tmp_6),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_6)
    };
}
pub unsafe fn _mm_store1_pd_12(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p.offset((0) as isize)) = {
        (*p.offset((1) as isize)) = value.lanes[(0) as usize];
        (*p.offset((1) as isize))
    };
}
pub unsafe fn _mm_store_pd1_13(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p.offset((0) as isize)) = {
        (*p.offset((1) as isize)) = value.lanes[(0) as usize];
        (*p.offset((1) as isize))
    };
}
pub unsafe fn _mm_storer_pd_14(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    (*p.offset((0) as isize)) = value.lanes[(1) as usize];
    (*p.offset((1) as isize)) = value.lanes[(0) as usize];
}
pub unsafe fn _mm_load_si128_15(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_8 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_9 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_9),
                (__tmp_8),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_8)
    };
    return result;
}
pub unsafe fn _mm_loadu_si128_16(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_10 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_11 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_11),
                (__tmp_10),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_10)
    };
    return result;
}
pub unsafe fn _mm_loadu_si64_17(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut value: i64 = 0_i64;
    {
        let mut __tmp_12 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<i64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_12), (::std::mem::size_of::<i64>()))
        }
        (__tmp_12)
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        ((value as u64) as i64) as _
    )));
}
pub unsafe fn _mm_storeu_si64_18(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_13 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (8_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_13), (p), (8_usize))
        }
        (p)
    };
}
pub unsafe fn _mm_loadu_si32_19(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut value: i32 = 0_i32;
    {
        let mut __tmp_14 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<i32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_14), (::std::mem::size_of::<i32>()))
        }
        (__tmp_14)
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        ((value as u32) as i64) as _
    )));
}
pub unsafe fn _mm_storeu_si32_20(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_15 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (4_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_15), (p), (4_usize))
        }
        (p)
    };
}
pub unsafe fn _mm_loadu_si16_21(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut value: i16 = 0_i16;
    {
        let mut __tmp_16 = { ((&mut value as *mut i16) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<i16>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_16), (::std::mem::size_of::<i16>()))
        }
        (__tmp_16)
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        ((value as u16) as i64) as _
    )));
}
pub unsafe fn _mm_storeu_si16_22(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_17 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (2_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_17), (p), (2_usize))
        }
        (p)
    };
}
pub unsafe fn _mm_loadl_epi64_23(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    return _mm_loadu_si64_17((p as *const ::libc::c_void));
}
pub unsafe fn _mm_storel_epi64_24(
    mut p: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_18 = { (p as *mut ::libc::c_void) };
        let mut __tmp_19 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (8_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_19), (__tmp_18), (8_usize))
        }
        (__tmp_18)
    };
}
pub unsafe fn _mm_store_si128_25(
    mut p: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_20 = { (p as *mut ::libc::c_void) };
        let mut __tmp_21 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_21),
                (__tmp_20),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_20)
    };
}
pub unsafe fn _mm_storeu_si128_26(
    mut p: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_22 = { (p as *mut ::libc::c_void) };
        let mut __tmp_23 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_23),
                (__tmp_22),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_22)
    };
}
pub unsafe fn _mm_stream_pd_27(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_24 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_24),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm_stream_si128_28(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_25 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_25),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm_stream_si32_29(mut p: *mut ::libc::c_void, mut value: i32) {
    {
        let mut __tmp_26 = { ((&mut value as *mut i32) as *const ::libc::c_void) };
        if (::std::mem::size_of::<i32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_26), (p), (::std::mem::size_of::<i32>()))
        }
        (p)
    };
}
pub unsafe fn _mm_stream_si64_30(mut p: *mut ::libc::c_void, mut value: i64) {
    {
        let mut __tmp_27 = { ((&mut value as *mut i64) as *const ::libc::c_void) };
        if (::std::mem::size_of::<i64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_27), (p), (::std::mem::size_of::<i64>()))
        }
        (p)
    };
}
pub unsafe fn _mm_maskmoveu_si128_31(
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *mut libc::c_char,
) {
    let mut bytes: ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16>,
        >((value).clone());
    let mut used: ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16>,
        >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if ((used.lanes[(i) as usize] as i32) < (0)) {
                    (*p.offset((i) as isize)) = bytes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_load_ps_32(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_28 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_29 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_29),
                (__tmp_28),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_28)
    };
    return result;
}
pub unsafe fn _mm_loadu_ps_33(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_30 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_31 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_31),
                (__tmp_30),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_30)
    };
    return result;
}
pub unsafe fn _mm_load_ss_34(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((*p) as _)));
}
pub unsafe fn _mm_load1_ps_35(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((*p) as _)));
}
pub unsafe fn _mm_loadr_ps_36(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ps(
        (*p.offset((0) as isize)) as _,
        (*p.offset((1) as isize)) as _,
        (*p.offset((2) as isize)) as _,
        (*p.offset((3) as isize)) as _
    )));
}
pub unsafe fn _mm_store_ss_37(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    (*p) = value.lanes[(0) as usize];
}
pub unsafe fn _mm_store_ps_38(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_32 = { (p as *mut ::libc::c_void) };
        let mut __tmp_33 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_33),
                (__tmp_32),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_32)
    };
}
pub unsafe fn _mm_storeu_ps_39(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_34 = { (p as *mut ::libc::c_void) };
        let mut __tmp_35 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_35),
                (__tmp_34),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_34)
    };
}
pub unsafe fn _mm_stream_ps_40(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_36 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_36),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm_store1_ps_41(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    (*p.offset((0) as isize)) = {
        (*p.offset((1) as isize)) = {
            (*p.offset((2) as isize)) = {
                (*p.offset((3) as isize)) = value.lanes[(0) as usize];
                (*p.offset((3) as isize))
            };
            (*p.offset((2) as isize))
        };
        (*p.offset((1) as isize))
    };
}
pub unsafe fn _mm_store_ps1_42(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    (*p.offset((0) as isize)) = {
        (*p.offset((1) as isize)) = {
            (*p.offset((2) as isize)) = {
                (*p.offset((3) as isize)) = value.lanes[(0) as usize];
                (*p.offset((3) as isize))
            };
            (*p.offset((2) as isize))
        };
        (*p.offset((1) as isize))
    };
}
pub unsafe fn _mm_storer_ps_43(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*p.offset((i) as isize)) = value.lanes[((3) - (i)) as usize];
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_lddqu_si128_44(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_37 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_38 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_38),
                (__tmp_37),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_37)
    };
    return result;
}
pub unsafe fn _mm_stream_load_si128_45(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    return _mm_load_si128_15((p as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>));
}
pub unsafe fn _mm_broadcast_ss_46(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((*p) as _)));
}
pub unsafe fn _mm256_broadcast_ss_47(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps((*p) as _)));
}
pub unsafe fn _mm256_broadcast_sd_48(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd((*p) as _)));
}
pub unsafe fn _mm256_broadcast_pd_49(
    mut p: *const ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128d(
        ((*p).clone()).into(),
        ((*p).clone()).into()
    )));
}
pub unsafe fn _mm256_broadcast_ps_50(
    mut p: *const ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128(
        ((*p).clone()).into(),
        ((*p).clone()).into()
    )));
}
pub unsafe fn _mm256_load_pd_51(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_39 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_40 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_40),
                (__tmp_39),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_39)
    };
    return result;
}
pub unsafe fn _mm256_store_pd_52(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_41 = { (p as *mut ::libc::c_void) };
        let mut __tmp_42 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_42),
                (__tmp_41),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_41)
    };
}
pub unsafe fn _mm256_loadu_pd_53(
    mut p: *const f64,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_43 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_44 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_44),
                (__tmp_43),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_43)
    };
    return result;
}
pub unsafe fn _mm256_storeu_pd_54(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_45 = { (p as *mut ::libc::c_void) };
        let mut __tmp_46 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_46),
                (__tmp_45),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_45)
    };
}
pub unsafe fn _mm256_stream_pd_55(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_47 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_47),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm256_load_ps_56(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_48 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_49 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_49),
                (__tmp_48),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_48)
    };
    return result;
}
pub unsafe fn _mm256_store_ps_57(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_50 = { (p as *mut ::libc::c_void) };
        let mut __tmp_51 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_51),
                (__tmp_50),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_50)
    };
}
pub unsafe fn _mm256_loadu_ps_58(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_52 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_53 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_53),
                (__tmp_52),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_52)
    };
    return result;
}
pub unsafe fn _mm256_storeu_ps_59(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_54 = { (p as *mut ::libc::c_void) };
        let mut __tmp_55 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_55),
                (__tmp_54),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_54)
    };
}
pub unsafe fn _mm256_stream_ps_60(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_56 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_56),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm256_load_si256_61(
    mut p: *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_57 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_58 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_58),
                (__tmp_57),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_57)
    };
    return result;
}
pub unsafe fn _mm256_loadu_si256_62(
    mut p: *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_59 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_60 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_60),
                (__tmp_59),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_59)
    };
    return result;
}
pub unsafe fn _mm256_lddqu_si256_63(
    mut p: *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_61 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_62 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_62),
                (__tmp_61),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_61)
    };
    return result;
}
pub unsafe fn _mm256_store_si256_64(
    mut p: *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_63 = { (p as *mut ::libc::c_void) };
        let mut __tmp_64 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_64),
                (__tmp_63),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_63)
    };
}
pub unsafe fn _mm256_storeu_si256_65(
    mut p: *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_65 = { (p as *mut ::libc::c_void) };
        let mut __tmp_66 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_66),
                (__tmp_65),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_65)
    };
}
pub unsafe fn _mm256_stream_si256_66(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_67 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_67),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm_maskload_ps_67(
    mut p: *const f32,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_maskstore_ps_68(
    mut p: *mut f32,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_maskload_pd_69(
    mut p: *const f64,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::from_first([0_f64]);
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_maskstore_pd_70(
    mut p: *mut f64,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_maskload_ps_71(
    mut p: *const f32,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::from_first([0_f32]);
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_maskstore_ps_72(
    mut p: *mut f32,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_maskload_pd_73(
    mut p: *const f64,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::from_first([0_f64]);
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_maskstore_pd_74(
    mut p: *mut f64,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_loadu2_m128_75(
    mut high: *const f32,
    mut low: *const f32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128(
        (_mm_loadu_ps_33(high,)).into(),
        (_mm_loadu_ps_33(low,)).into()
    )));
}
pub unsafe fn _mm256_storeu2_m128_76(
    mut high: *mut f32,
    mut low: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    _mm_storeu_ps_39(
        low,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castps256_ps128(
            ((value).clone()).into()
        ))),
    );
    _mm_storeu_ps_39(
        high,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_ps(
            ((value).clone()).into(),
            1
        ))),
    );
}
pub unsafe fn _mm256_loadu2_m128d_77(
    mut high: *const f64,
    mut low: *const f64,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128d(
        (_mm_loadu_pd_1(high,)).into(),
        (_mm_loadu_pd_1(low,)).into()
    )));
}
pub unsafe fn _mm256_storeu2_m128d_78(
    mut high: *mut f64,
    mut low: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    _mm_storeu_pd_11(
        low,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castpd256_pd128(
            ((value).clone()).into()
        ))),
    );
    _mm_storeu_pd_11(
        high,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_pd(
            ((value).clone()).into(),
            1
        ))),
    );
}
pub unsafe fn _mm256_loadu2_m128i_79(
    mut high: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut low: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128i(
        (_mm_loadu_si128_16(high,)).into(),
        (_mm_loadu_si128_16(low,)).into()
    )));
}
pub unsafe fn _mm256_storeu2_m128i_80(
    mut high: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut low: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    _mm_storeu_si128_26(
        low,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castsi256_si128(
            ((value).clone()).into()
        ))),
    );
    _mm_storeu_si128_26(
        high,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_si256(
            ((value).clone()).into(),
            1
        ))),
    );
}
pub unsafe fn _mm256_stream_load_si256_81(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    return _mm256_load_si256_61((p as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>));
}
pub unsafe fn _mm_maskload_epi32_82(
    mut p: *const i32,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_maskstore_epi32_83(
    mut p: *mut i32,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((value).clone());
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_maskload_epi64_84(
    mut p: *const i64,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::from_first([0_i64]);
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_maskstore_epi64_85(
    mut p: *mut i64,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_maskload_epi32_86(
    mut p: *const i32,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>>::from_first([0]);
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((result).clone());
}
pub unsafe fn _mm256_maskstore_epi32_87(
    mut p: *mut i32,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((value).clone());
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_maskload_epi64_88(
    mut p: *const i64,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::from_first([0_i64]);
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    result.lanes[(i) as usize] = (*p.offset((i) as isize));
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_maskstore_epi64_89(
    mut p: *mut i64,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (value).clone();
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    (*p.offset((i) as isize)) = lanes.lanes[(i) as usize];
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_mask_i32gather_epi32_90(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut others: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((other).clone());
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: i32 = 0_i32;
                    {
                        let mut __tmp_68 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_69 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_69),
                                (__tmp_68),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_68)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_i32gather_epi32_91(
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: i32 = 0_i32;
                {
                    let mut __tmp_70 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                    let mut __tmp_71 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_71),
                            (__tmp_70),
                            (::std::mem::size_of::<i32>()),
                        )
                    }
                    (__tmp_70)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_mask_i32gather_epi64_92(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::from_first([0_i64]);
    let mut others: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: i64 = 0_i64;
                    {
                        let mut __tmp_72 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                        let mut __tmp_73 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_73),
                                (__tmp_72),
                                (::std::mem::size_of::<i64>()),
                            )
                        }
                        (__tmp_72)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i32gather_epi64_93(
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::from_first([0_i64]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: i64 = 0_i64;
                {
                    let mut __tmp_74 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                    let mut __tmp_75 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_75),
                            (__tmp_74),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_74)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_i32gather_ps_94(
    mut other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut others: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: f32 = 0_f32;
                    {
                        let mut __tmp_76 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_77 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_77),
                                (__tmp_76),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_76)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i32gather_ps_95(
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: f32 = 0_f32;
                {
                    let mut __tmp_78 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                    let mut __tmp_79 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_79),
                            (__tmp_78),
                            (::std::mem::size_of::<f32>()),
                        )
                    }
                    (__tmp_78)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_i32gather_pd_96(
    mut other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::from_first([0_f64]);
    let mut others: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: f64 = 0_f64;
                    {
                        let mut __tmp_80 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_81 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_81),
                                (__tmp_80),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_80)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i32gather_pd_97(
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::from_first([0_f64]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: f64 = 0_f64;
                {
                    let mut __tmp_82 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                    let mut __tmp_83 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_83),
                            (__tmp_82),
                            (::std::mem::size_of::<f64>()),
                        )
                    }
                    (__tmp_82)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_i64gather_epi32_98(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut others: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((other).clone());
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: i32 = 0_i32;
                    {
                        let mut __tmp_84 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_85 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_85),
                                (__tmp_84),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_84)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_i64gather_epi32_99(
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: i32 = 0_i32;
                {
                    let mut __tmp_86 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                    let mut __tmp_87 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_87),
                            (__tmp_86),
                            (::std::mem::size_of::<i32>()),
                        )
                    }
                    (__tmp_86)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_mask_i64gather_epi64_100(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::from_first([0_i64]);
    let mut others: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: i64 = 0_i64;
                    {
                        let mut __tmp_88 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                        let mut __tmp_89 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_89),
                                (__tmp_88),
                                (::std::mem::size_of::<i64>()),
                            )
                        }
                        (__tmp_88)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i64gather_epi64_101(
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::from_first([0_i64]);
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: i64 = 0_i64;
                {
                    let mut __tmp_90 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                    let mut __tmp_91 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_91),
                            (__tmp_90),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_90)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_i64gather_ps_102(
    mut other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut others: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: f32 = 0_f32;
                    {
                        let mut __tmp_92 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_93 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_93),
                                (__tmp_92),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_92)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i64gather_ps_103(
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: f32 = 0_f32;
                {
                    let mut __tmp_94 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                    let mut __tmp_95 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_95),
                            (__tmp_94),
                            (::std::mem::size_of::<f32>()),
                        )
                    }
                    (__tmp_94)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_i64gather_pd_104(
    mut other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::from_first([0_f64]);
    let mut others: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: f64 = 0_f64;
                    {
                        let mut __tmp_96 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_97 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_97),
                                (__tmp_96),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_96)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_i64gather_pd_105(
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::from_first([0_f64]);
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut value: f64 = 0_f64;
                {
                    let mut __tmp_98 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                    let mut __tmp_99 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_99),
                            (__tmp_98),
                            (::std::mem::size_of::<f64>()),
                        )
                    }
                    (__tmp_98)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i32gather_epi32_106(
    mut other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>>::from_first([0]);
    let mut others: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((other).clone());
    let mut indices: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: i32 = 0_i32;
                    {
                        let mut __tmp_100 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_101 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_101),
                                (__tmp_100),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_100)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((result).clone());
}
pub unsafe fn _mm256_i32gather_epi32_107(
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>>::from_first([0]);
    let mut indices: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut value: i32 = 0_i32;
                {
                    let mut __tmp_102 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                    let mut __tmp_103 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_103),
                            (__tmp_102),
                            (::std::mem::size_of::<i32>()),
                        )
                    }
                    (__tmp_102)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((result).clone());
}
pub unsafe fn _mm256_mask_i32gather_epi64_108(
    mut other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::from_first([0_i64]);
    let mut others: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: i64 = 0_i64;
                    {
                        let mut __tmp_104 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                        let mut __tmp_105 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_105),
                                (__tmp_104),
                                (::std::mem::size_of::<i64>()),
                            )
                        }
                        (__tmp_104)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i32gather_epi64_109(
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::from_first([0_i64]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: i64 = 0_i64;
                {
                    let mut __tmp_106 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                    let mut __tmp_107 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_107),
                            (__tmp_106),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_106)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i32gather_ps_110(
    mut other: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::from_first([0_f32]);
    let mut others: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: f32 = 0_f32;
                    {
                        let mut __tmp_108 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_109 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_109),
                                (__tmp_108),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_108)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i32gather_ps_111(
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::from_first([0_f32]);
    let mut indices: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut value: f32 = 0_f32;
                {
                    let mut __tmp_110 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                    let mut __tmp_111 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_111),
                            (__tmp_110),
                            (::std::mem::size_of::<f32>()),
                        )
                    }
                    (__tmp_110)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i32gather_pd_112(
    mut other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::from_first([0_f64]);
    let mut others: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: f64 = 0_f64;
                    {
                        let mut __tmp_112 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_113 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_113),
                                (__tmp_112),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_112)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i32gather_pd_113(
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::from_first([0_f64]);
    let mut indices: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: f64 = 0_f64;
                {
                    let mut __tmp_114 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                    let mut __tmp_115 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_115),
                            (__tmp_114),
                            (::std::mem::size_of::<f64>()),
                        )
                    }
                    (__tmp_114)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i64gather_epi32_114(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut others: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((other).clone());
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: i32 = 0_i32;
                    {
                        let mut __tmp_116 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_117 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_117),
                                (__tmp_116),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_116)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm256_i64gather_epi32_115(
    mut p: *const i32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: i32 = 0_i32;
                {
                    let mut __tmp_118 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                    let mut __tmp_119 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_119),
                            (__tmp_118),
                            (::std::mem::size_of::<i32>()),
                        )
                    }
                    (__tmp_118)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm256_mask_i64gather_epi64_116(
    mut other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::from_first([0_i64]);
    let mut others: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (mask).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: i64 = 0_i64;
                    {
                        let mut __tmp_120 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                        let mut __tmp_121 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_121),
                                (__tmp_120),
                                (::std::mem::size_of::<i64>()),
                            )
                        }
                        (__tmp_120)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i64gather_epi64_117(
    mut p: *const i64,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::from_first([0_i64]);
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: i64 = 0_i64;
                {
                    let mut __tmp_122 = { ((&mut value as *mut i64) as *mut ::libc::c_void) };
                    let mut __tmp_123 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_123),
                            (__tmp_122),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_122)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i64gather_ps_118(
    mut other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut others: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0)) {
                    let mut value: f32 = 0_f32;
                    {
                        let mut __tmp_124 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_125 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_125),
                                (__tmp_124),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_124)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i64gather_ps_119(
    mut p: *const f32,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::from_first([0_f32]);
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: f32 = 0_f32;
                {
                    let mut __tmp_126 = { ((&mut value as *mut f32) as *mut ::libc::c_void) };
                    let mut __tmp_127 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_127),
                            (__tmp_126),
                            (::std::mem::size_of::<f32>()),
                        )
                    }
                    (__tmp_126)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_mask_i64gather_pd_120(
    mut other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::from_first([0_f64]);
    let mut others: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    let mut used: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((mask).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                result.lanes[(i) as usize] = others.lanes[(i) as usize];
                if ((used.lanes[(i) as usize]) < (0_i64)) {
                    let mut value: f64 = 0_f64;
                    {
                        let mut __tmp_128 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_129 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_129),
                                (__tmp_128),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_128)
                    };
                    result.lanes[(i) as usize] = value;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm256_i64gather_pd_121(
    mut p: *const f64,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::from_first([0_f64]);
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                let mut value: f64 = 0_f64;
                {
                    let mut __tmp_130 = { ((&mut value as *mut f64) as *mut ::libc::c_void) };
                    let mut __tmp_131 = {
                        ((p as *const libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<f64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_131),
                            (__tmp_130),
                            (::std::mem::size_of::<f64>()),
                        )
                    }
                    (__tmp_130)
                };
                result.lanes[(i) as usize] = value;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mulx_u32_122(mut a: u32, mut b: u32, mut high: *mut u32) -> u32 {
    let mut product: u64 = (a as u64).wrapping_mul((b as u64));
    (*high) = (((product) >> (32)) as u32);
    return (product as u32);
}
pub unsafe fn _mulx_u64_123(mut a: u64, mut b: u64, mut high: *mut u64) -> u64 {
    let mut product: u128 = (a as u128).wrapping_mul((b as u128));
    (*high) = (((product) >> (64)) as u64);
    return (product as u64);
}
pub unsafe fn _addcarry_u32_124(mut carry: u8, mut a: u32, mut b: u32, mut result: *mut u32) -> u8 {
    let mut sum: u64 = ((a as u64).wrapping_add((b as u64)))
        .wrapping_add(((((carry as i32) != (0)) as i32) as u64));
    (*result) = (sum as u32);
    return (((sum) >> (32)) as u8);
}
pub unsafe fn _subborrow_u32_125(
    mut borrow: u8,
    mut a: u32,
    mut b: u32,
    mut result: *mut u32,
) -> u8 {
    let mut difference: u64 = ((a as u64).wrapping_sub((b as u64)))
        .wrapping_sub(((((borrow as i32) != (0)) as i32) as u64));
    (*result) = (difference as u32);
    return (((((difference) >> (32)) != (0_u64)) as i32) as u8);
}
pub unsafe fn _addcarry_u64_126(mut carry: u8, mut a: u64, mut b: u64, mut result: *mut u64) -> u8 {
    let mut sum: u128 = ((a as u128).wrapping_add((b as u128)))
        .wrapping_add(((((carry as i32) != (0)) as i32) as u128));
    (*result) = (sum as u64);
    return (((sum) >> (64)) as u8);
}
pub unsafe fn _subborrow_u64_127(
    mut borrow: u8,
    mut a: u64,
    mut b: u64,
    mut result: *mut u64,
) -> u8 {
    let mut difference: u128 = ((a as u128).wrapping_sub((b as u128)))
        .wrapping_sub(((((borrow as i32) != (0)) as i32) as u128));
    (*result) = (difference as u64);
    return (((((difference) >> (64)) != (0_u128)) as i32) as u8);
}
pub unsafe fn _addcarryx_u32_128(
    mut carry: u8,
    mut a: u32,
    mut b: u32,
    mut result: *mut u32,
) -> u8 {
    return _addcarry_u32_124(carry, a, b, result);
}
pub unsafe fn _addcarryx_u64_129(
    mut carry: u8,
    mut a: u64,
    mut b: u64,
    mut result: *mut u64,
) -> u8 {
    return _addcarry_u64_126(carry, a, b, result);
}
pub unsafe fn _loadbe_i16_130(mut p: *const ::libc::c_void) -> i16 {
    let mut value: u16 = 0_u16;
    {
        let mut __tmp_132 = { ((&mut value as *mut u16) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u16>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_132), (::std::mem::size_of::<u16>()))
        }
        (__tmp_132)
    };
    return (((value).swap_bytes()) as i16);
}
pub unsafe fn _storebe_i16_131(mut p: *mut ::libc::c_void, mut value: i16) {
    let mut swapped: u16 = (value as u16).swap_bytes();
    {
        let mut __tmp_133 = { ((&mut swapped as *mut u16) as *const ::libc::c_void) };
        if (::std::mem::size_of::<u16>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_133), (p), (::std::mem::size_of::<u16>()))
        }
        (p)
    };
}
pub unsafe fn _loadbe_i32_132(mut p: *const ::libc::c_void) -> i32 {
    let mut value: u32 = 0_u32;
    {
        let mut __tmp_134 = { ((&mut value as *mut u32) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_134), (::std::mem::size_of::<u32>()))
        }
        (__tmp_134)
    };
    return (((value).swap_bytes()) as i32);
}
pub unsafe fn _storebe_i32_133(mut p: *mut ::libc::c_void, mut value: i32) {
    let mut swapped: u32 = (value as u32).swap_bytes();
    {
        let mut __tmp_135 = { ((&mut swapped as *mut u32) as *const ::libc::c_void) };
        if (::std::mem::size_of::<u32>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_135), (p), (::std::mem::size_of::<u32>()))
        }
        (p)
    };
}
pub unsafe fn _loadbe_i64_134(mut p: *const ::libc::c_void) -> i64 {
    let mut value: u64 = 0_u64;
    {
        let mut __tmp_136 = { ((&mut value as *mut u64) as *mut ::libc::c_void) };
        if (::std::mem::size_of::<u64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_136), (::std::mem::size_of::<u64>()))
        }
        (__tmp_136)
    };
    return (((value).swap_bytes()) as i64);
}
pub unsafe fn _storebe_i64_135(mut p: *mut ::libc::c_void, mut value: i64) {
    let mut swapped: u64 = (value as u64).swap_bytes();
    {
        let mut __tmp_137 = { ((&mut swapped as *mut u64) as *const ::libc::c_void) };
        if (::std::mem::size_of::<u64>()) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_137), (p), (::std::mem::size_of::<u64>()))
        }
        (p)
    };
}
pub unsafe fn show_136(mut name: *const libc::c_char, mut p: *const ::libc::c_void, mut n: i32) {
    let mut b: [u8; 64] = [0_u8; 64];
    {
        let mut __tmp_138 = { (b.as_mut_ptr() as *mut ::libc::c_void) };
        let mut __tmp_139 = { (n as usize) };
        if (__tmp_139) != 0 {
            ::std::ptr::copy_nonoverlapping((p), (__tmp_138), (__tmp_139))
        }
        (__tmp_138)
    };
    libc::printf(
        (c"%s ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name),
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (n)) {
            'for_body: {
                libc::printf(
                    (c"%02x".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (b[(i) as usize] as i32),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
}
pub static mut v128i_137: std::cell::LazyCell<
    [::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default(); 3]
});
pub static mut v128_138: std::cell::LazyCell<
    [::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default(); 3]
});
pub static mut v128d_139: std::cell::LazyCell<
    [::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default(); 3]
});
pub static mut v256i_140: std::cell::LazyCell<
    [::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default(); 3]
});
pub static mut v256_141: std::cell::LazyCell<
    [::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default(); 3]
});
pub static mut v256d_142: std::cell::LazyCell<
    [::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>; 3],
> = std::cell::LazyCell::new(|| unsafe {
    [<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default(); 3]
});
pub static mut mem_143: std::cell::LazyCell<[u8; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 128] });
pub static mut mem2_144: std::cell::LazyCell<[u8; 128]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 128] });
pub unsafe fn reset_145() {
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (128)) {
            'for_body: {
                {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))[(i) as usize] =
                        ((((i) * (7)) + (1)) as u8);
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))[(i) as usize] = 17_u8
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut bytes: [i8; 96] = [0_i8; 96];
    let mut f: [f32; 24] = [0_f32; 24];
    let mut d: [f64; 12] = [0_f64; 12];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (96)) {
            'for_body: {
                bytes[(i) as usize] = ((((i) * (37)) + ((i) >> (3))) as i8);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (24)) {
            'for_body: {
                f[(i) as usize] = ((((i) - (9)) as f32) * (1.75_f32));
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (12)) {
            'for_body: {
                d[(i) as usize] = ((((i) - (4)) as f64) * (2.25_f64));
            }
            i.prefix_inc();
        }
    }
    {
        let mut __tmp_140 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_140),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_141 = { (bytes.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_141),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_142 = { (f.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_142),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_143 = { (f.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_143),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_144 = { (d.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_144),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_145 = { (d.as_mut_ptr() as *const ::libc::c_void) };
        if (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>; 3]>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_145),
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142)).as_mut_ptr()
                    as *mut ::libc::c_void),
                (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>; 3]>()),
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    let mut i4: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_epi32(3, 0, 5, 2)));
    let mut l2: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(1, 4)));
    let mut i8: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(3, 0, 5, 2, 7, 1, 6, 4)));
    let mut l4: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi64x(3, 0, 5, 2)));
    reset_145();
    {
        let mut r: u8 = _addcarry_u32_124(
            250_u8,
            5_u32,
            250_u32,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_addcarry_u32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u8 = _subborrow_u32_125(
            250_u8,
            5_u32,
            250_u32,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_subborrow_u32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u8 = _addcarry_u64_126(
            250_u8,
            5_u64,
            250_u64,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_addcarry_u64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u8 = _subborrow_u64_127(
            250_u8,
            5_u64,
            250_u64,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_subborrow_u64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u8 = _addcarryx_u32_128(
            250_u8,
            5_u32,
            250_u32,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_addcarryx_u32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u8 = _addcarryx_u64_129(
            250_u8,
            5_u64,
            250_u64,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u8) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u8>() as i32);
            show_136((c"_addcarryx_u64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_stream_load_si256_81(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_stream_load_si256".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_maskload_epi32_82(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_maskload_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
        let _value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
        _mm_maskstore_epi32_83(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize)) as *mut i32),
            _mask,
            _value,
        )
    });
    show_136(
        (c"_mm_maskstore_epi32".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_maskload_epi64_84(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_maskload_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
        let _value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
        _mm_maskstore_epi64_85(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize)) as *mut i64),
            _mask,
            _value,
        )
    });
    show_136(
        (c"_mm_maskstore_epi64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_maskload_epi32_86(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_maskload_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize];
        let _value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(1) as usize];
        _mm256_maskstore_epi32_87(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize)) as *mut i32),
            _mask,
            _value,
        )
    });
    show_136(
        (c"_mm256_maskstore_epi32".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_maskload_epi64_88(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_maskload_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize];
        let _value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(1) as usize];
        _mm256_maskstore_epi64_89(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize)) as *mut i64),
            _mask,
            _value,
        )
    });
    show_136(
        (c"_mm256_maskstore_epi64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
            _mm_mask_i32gather_epi32_90(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i32),
                i4,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i32gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_i32gather_epi32_91(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            i4,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i32gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
            _mm_mask_i32gather_epi64_92(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i64),
                i4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i32gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_i32gather_epi64_93(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            i4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i32gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(1) as usize];
            _mm_mask_i32gather_ps_94(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f32),
                i4,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i32gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_i32gather_ps_95(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            i4,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i32gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(1) as usize];
            _mm_mask_i32gather_pd_96(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f64),
                i4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i32gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_i32gather_pd_97(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            i4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i32gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
            _mm_mask_i64gather_epi32_98(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i32),
                l2,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i64gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_i64gather_epi32_99(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            l2,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i64gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
            _mm_mask_i64gather_epi64_100(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i64),
                l2,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i64gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_i64gather_epi64_101(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            l2,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i64gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(1) as usize];
            _mm_mask_i64gather_ps_102(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f32),
                l2,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i64gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_i64gather_ps_103(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            l2,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i64gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(1) as usize];
            _mm_mask_i64gather_pd_104(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f64),
                l2,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_mask_i64gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_i64gather_pd_105(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            l2,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_i64gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(1) as usize];
            _mm256_mask_i32gather_epi32_106(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i32),
                i8,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i32gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_i32gather_epi32_107(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            i8,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i32gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(1) as usize];
            _mm256_mask_i32gather_epi64_108(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i64),
                i4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i32gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_i32gather_epi64_109(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            i4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i32gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(1) as usize];
            _mm256_mask_i32gather_ps_110(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f32),
                i8,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i32gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_i32gather_ps_111(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            i8,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i32gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(1) as usize];
            _mm256_mask_i32gather_pd_112(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f64),
                i4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i32gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_i32gather_pd_113(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            i4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i32gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
            _mm256_mask_i64gather_epi32_114(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i32),
                l4,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm256_mask_i64gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm256_i64gather_epi32_115(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i32),
            l4,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm256_i64gather_epi32".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(1) as usize];
            _mm256_mask_i64gather_epi64_116(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const i64),
                l4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i64gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_i64gather_epi64_117(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const i64),
            l4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i64gather_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = ({
            let _other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(1) as usize];
            _mm256_mask_i64gather_ps_118(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f32),
                l4,
                _mask,
                4,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm256_mask_i64gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm256_i64gather_ps_119(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            l4,
            4,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm256_i64gather_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = ({
            let _other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize];
            let _mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
                (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(1) as usize];
            _mm256_mask_i64gather_pd_120(
                _other,
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize)) as *const f64),
                l4,
                _mask,
                8,
            )
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_mask_i64gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_i64gather_pd_121(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            l4,
            8,
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_i64gather_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_broadcast_ss_46(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_broadcast_ss".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_broadcast_ss_47(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_broadcast_ss".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_broadcast_sd_48(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_broadcast_sd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_broadcast_pd_49(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_broadcast_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_broadcast_ps_50(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_broadcast_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_load_pd_51(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136((c"_mm256_load_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_store_pd_52(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize],
    );
    show_136(
        (c"_mm256_store_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_loadu_pd_53(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_storeu_pd_54(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize],
    );
    show_136(
        (c"_mm256_storeu_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm256_stream_pd_55(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize],
    );
    show_136(
        (c"_mm256_stream_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_load_ps_56(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136((c"_mm256_load_ps".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_store_ps_57(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(0) as usize],
    );
    show_136(
        (c"_mm256_store_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_loadu_ps_58(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_storeu_ps_59(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(0) as usize],
    );
    show_136(
        (c"_mm256_storeu_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm256_stream_ps_60(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(0) as usize],
    );
    show_136(
        (c"_mm256_stream_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_load_si256_61(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_load_si256".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_loadu_si256_62(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu_si256".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = _mm256_lddqu_si256_63(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_lddqu_si256".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_store_si256_64(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize))
            as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
    );
    show_136(
        (c"_mm256_store_si256".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm256_storeu_si256_65(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize))
            as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
    );
    show_136(
        (c"_mm256_storeu_si256".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm256_stream_si256_66(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
    );
    show_136(
        (c"_mm256_stream_si256".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_maskload_ps_67(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_maskload_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_maskstore_ps_68(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(1) as usize],
    );
    show_136(
        (c"_mm_maskstore_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_maskload_pd_69(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_maskload_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_maskstore_pd_70(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(1) as usize],
    );
    show_136(
        (c"_mm_maskstore_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = _mm256_maskload_ps_71(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_maskload_ps".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_maskstore_ps_72(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(1) as usize],
    );
    show_136(
        (c"_mm256_maskstore_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = _mm256_maskload_pd_73(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_maskload_pd".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm256_maskstore_pd_74(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(1) as usize],
    );
    show_136(
        (c"_mm256_maskstore_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> = ({
            let _high: *const f32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32);
            let _low: *const f32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((32) as isize)) as *const f32);
            _mm256_loadu2_m128_75(_high, _low)
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu2_m128".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _high: *mut f32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32);
        let _low: *mut f32 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((32) as isize)) as *mut f32);
        _mm256_storeu2_m128_76(
            _high,
            _low,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256_141))[(0) as usize],
        )
    });
    show_136(
        (c"_mm256_storeu2_m128".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = ({
            let _high: *const f64 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64);
            let _low: *const f64 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((32) as isize)) as *const f64);
            _mm256_loadu2_m128d_77(_high, _low)
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu2_m128d".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _high: *mut f64 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64);
        let _low: *mut f64 = (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((32) as isize)) as *mut f64);
        _mm256_storeu2_m128d_78(
            _high,
            _low,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256d_142))[(0) as usize],
        )
    });
    show_136(
        (c"_mm256_storeu2_m128d".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = ({
            let _high: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((0) as isize))
                    as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>);
            let _low: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                    .as_mut_ptr()
                    .offset((32) as isize))
                    as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>);
            _mm256_loadu2_m128i_79(_high, _low)
        });
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32);
            show_136(
                (c"_mm256_loadu2_m128i".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    ({
        let _high: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize))
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>);
        let _low: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((32) as isize))
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>);
        _mm256_storeu2_m128i_80(
            _high,
            _low,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v256i_140))[(0) as usize],
        )
    });
    show_136(
        (c"_mm256_storeu2_m128i".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: u32 = _mulx_u32_122(
            250_u32,
            5_u32,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u32) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u32>() as i32);
            show_136((c"_mulx_u32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: u64 = _mulx_u64_123(
            250_u64,
            5_u64,
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr() as *mut u64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut u64) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<u64>() as i32);
            show_136((c"_mulx_u64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_load_pd_0(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_loadu_pd_1(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadu_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_load1_pd_2(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load1_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_loadr_pd_3(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadr_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_load_sd_4(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load_sd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_loadh_pd_5(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadh_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = _mm_loadl_pd_6(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f64),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadl_pd".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_store_sd_7(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_store_sd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storel_pd_8(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_storel_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storeh_pd_9(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_storeh_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store_pd_10(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_store_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storeu_pd_11(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store1_pd_12(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_store1_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store_pd1_13(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_store_pd1".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storer_pd_14(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f64),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_storer_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_load_si128_15(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load_si128".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadu_si128_16(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_loadu_si128".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadu_si64_17(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadu_si64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_storeu_si64_18(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_si64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadu_si32_19(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadu_si32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_storeu_si32_20(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_si32".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadu_si16_21(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadu_si16".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_storeu_si16_22(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_si16".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadl_epi64_23(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_loadl_epi64".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_storel_epi64_24(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize))
            as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_storel_epi64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store_si128_25(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize))
            as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_store_si128".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storeu_si128_26(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize))
            as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_si128".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_stream_pd_27(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128d_139))[(0) as usize],
    );
    show_136(
        (c"_mm_stream_pd".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_stream_si128_28(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize],
    );
    show_136(
        (c"_mm_stream_si128".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_stream_si32_29(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        250,
    );
    show_136(
        (c"_mm_stream_si32".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_stream_si64_30(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        250_i64,
    );
    show_136(
        (c"_mm_stream_si64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    ({
        let _value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(0) as usize];
        let _mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (*std::cell::LazyCell::force_mut(&mut *&raw mut v128i_137))[(1) as usize];
        _mm_maskmoveu_si128_31(
            _value,
            _mask,
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
                .as_mut_ptr()
                .offset((0) as isize)) as *mut libc::c_char),
        )
    });
    show_136(
        (c"_mm_maskmoveu_si128".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: i16 = _loadbe_i16_130(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut i16) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<i16>() as i32);
            show_136((c"_loadbe_i16".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _storebe_i16_131(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        250_i16,
    );
    show_136(
        (c"_storebe_i16".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: i32 = _loadbe_i32_132(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut i32) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<i32>() as i32);
            show_136((c"_loadbe_i32".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _storebe_i32_133(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        250,
    );
    show_136(
        (c"_storebe_i32".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: i64 = _loadbe_i64_134(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r as *mut i64) as *const ::libc::c_void);
            let _n: i32 = (::std::mem::size_of::<i64>() as i32);
            show_136((c"_loadbe_i64".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _storebe_i64_135(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        250_i64,
    );
    show_136(
        (c"_storebe_i64".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_lddqu_si128_44(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize))
                as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_lddqu_si128".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_stream_load_si128_45(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const ::libc::c_void),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32);
            show_136(
                (c"_mm_stream_load_si128".as_ptr().cast_mut()).cast_const(),
                _p,
                _n,
            )
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_load_ps_32(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load_ps".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_loadu_ps_33(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadu_ps".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_load_ss_34(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load_ss".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_load1_ps_35(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_load1_ps".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    {
        let mut r: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = _mm_loadr_ps_36(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_143))
                .as_mut_ptr()
                .offset((0) as isize)) as *const f32),
        );
        ({
            let _p: *const ::libc::c_void = ((&mut r
                as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *const ::libc::c_void);
            let _n: i32 =
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32);
            show_136((c"_mm_loadr_ps".as_ptr().cast_mut()).cast_const(), _p, _n)
        });
        show_136(
            (c"+".as_ptr().cast_mut()).cast_const(),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
                as *const ::libc::c_void),
            8,
        );
    }
    reset_145();
    _mm_store_ss_37(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_store_ss".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store_ps_38(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_store_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storeu_ps_39(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_storeu_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_stream_ps_40(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut ::libc::c_void),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_stream_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store1_ps_41(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_store1_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_store_ps1_42(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_store_ps1".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    reset_145();
    _mm_storer_ps_43(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144))
            .as_mut_ptr()
            .offset((0) as isize)) as *mut f32),
        (*std::cell::LazyCell::force_mut(&mut *&raw mut v128_138))[(0) as usize],
    );
    show_136(
        (c"_mm_storer_ps".as_ptr().cast_mut()).cast_const(),
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut mem2_144)).as_mut_ptr()
            as *const ::libc::c_void),
        64,
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const v128i_137);
    std::cell::LazyCell::force(&*&raw const v128_138);
    std::cell::LazyCell::force(&*&raw const v128d_139);
    std::cell::LazyCell::force(&*&raw const v256i_140);
    std::cell::LazyCell::force(&*&raw const v256_141);
    std::cell::LazyCell::force(&*&raw const v256d_142);
    std::cell::LazyCell::force(&*&raw const mem_143);
    std::cell::LazyCell::force(&*&raw const mem2_144);
}
