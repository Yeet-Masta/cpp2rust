#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _mm_loadu_si128_0(
    mut p: *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_0 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_1 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_1),
                (__tmp_0),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_0)
    };
    return result;
}
pub unsafe fn _mm256_loadu_si256_1(
    mut p: *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut result: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_2 = {
            ((&mut result as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_3 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_3),
                (__tmp_2),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_2)
    };
    return result;
}
pub unsafe fn _mm512_loadu_si512_2(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_4 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (p),
                (__tmp_4),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
            )
        }
        (__tmp_4)
    };
    return value;
}
pub unsafe fn _mm512_mask_loadu_pd_3(
    mut other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let mut result: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (other).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f64 = 0_f64;
                    {
                        let mut __tmp_5 = { ((&mut lane as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_6 = {
                            ((p as *const libc::c_char).offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_6),
                                (__tmp_5),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_5)
                    };
                    result.lanes[(i) as usize] = lane;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm512_mask_store_pd_4(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut value: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) {
    let mut lanes: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (value).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f64 = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_7 = {
                            ((p as *mut libc::c_char).offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_8 = { ((&mut lane as *mut f64) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_8),
                                (__tmp_7),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_7)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm512_store_epi64_5(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
) {
    {
        let mut __tmp_9 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_9),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm512_mask_cvtsepi64_storeu_epi8_6(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
) {
    let mut lanes: ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm512_cvtsepi64_epi8(((value).clone()).into())
        )));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: libc::c_char = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_10 = {
                            ((p as *mut libc::c_char).offset(
                                ((i as usize)
                                    .wrapping_mul((::std::mem::size_of::<libc::c_char>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_11 =
                            { ((&mut lane as *mut libc::c_char) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<libc::c_char>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_11),
                                (__tmp_10),
                                (::std::mem::size_of::<libc::c_char>()),
                            )
                        }
                        (__tmp_10)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _load_mask16_7(mut p: *mut u16) -> u16 {
    return (*p);
}
pub unsafe fn _mm512_stream_load_si512_8(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_12 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (p),
                (__tmp_12),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
            )
        }
        (__tmp_12)
    };
    return value;
}
pub unsafe fn _mm512_stream_ps_9(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
) {
    {
        let mut __tmp_13 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_13),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm512_mask_expandloadu_ps_10(
    mut other: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
    mut mask: u16,
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let mut result: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> = (other).clone();
    let mut next: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f32 = 0_f32;
                    {
                        let mut __tmp_14 = { ((&mut lane as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_15 = {
                            ((p as *const libc::c_char).offset(
                                ((next.postfix_inc() as usize)
                                    .wrapping_mul((::std::mem::size_of::<f32>() as usize)))
                                    as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_15),
                                (__tmp_14),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_14)
                    };
                    result.lanes[(i) as usize] = lane;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm512_mask_i32gather_ps_11(
    mut other: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
    mut mask: u16,
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: *const ::libc::c_void,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let mut result: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>::from_first([0_f32]);
    let mut others: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
        ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                let mut lane: f32 = others.lanes[(i) as usize];
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    {
                        let mut __tmp_16 = { ((&mut lane as *mut f32) as *mut ::libc::c_void) };
                        let mut __tmp_17 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_17),
                                (__tmp_16),
                                (::std::mem::size_of::<f32>()),
                            )
                        }
                        (__tmp_16)
                    };
                }
                result.lanes[(i) as usize] = lane;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm512_i64scatter_epi64_12(
    mut p: *mut ::libc::c_void,
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let mut lanes: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (value).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut lane: i64 = lanes.lanes[(i) as usize];
                {
                    let mut __tmp_18 = {
                        ((p as *mut libc::c_char)
                            .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                            as *mut ::libc::c_void)
                    };
                    let mut __tmp_19 = { ((&mut lane as *mut i64) as *const ::libc::c_void) };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_19),
                            (__tmp_18),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_18)
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm512_mask_i32logather_pd_13(
    mut other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: *const ::libc::c_void,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let mut result: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>::from_first([0_f64]);
    let mut others: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (other).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
        ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut lane: f64 = others.lanes[(i) as usize];
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    {
                        let mut __tmp_20 = { ((&mut lane as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_21 = {
                            ((p as *const libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_21),
                                (__tmp_20),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_20)
                    };
                }
                result.lanes[(i) as usize] = lane;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm512_i32logather_epi64_14(
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: *const ::libc::c_void,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let mut result: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>::from_first([0_i64]);
    let mut indices: ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
        ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut lane: i64 = 0_i64;
                {
                    let mut __tmp_22 = { ((&mut lane as *mut i64) as *mut ::libc::c_void) };
                    let mut __tmp_23 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_23),
                            (__tmp_22),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_22)
                };
                result.lanes[(i) as usize] = lane;
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm512_mask_i32loscatter_pd_15(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut value: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let mut lanes: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (value).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
        ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f64 = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_24 = {
                            ((p as *mut libc::c_char).offset(
                                ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_25 = { ((&mut lane as *mut f64) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_25),
                                (__tmp_24),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_24)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm512_i32loscatter_epi64_16(
    mut p: *mut ::libc::c_void,
    mut index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let mut lanes: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (value).clone();
    let mut indices: ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
        ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
    >((index).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                let mut lane: i64 = lanes.lanes[(i) as usize];
                {
                    let mut __tmp_26 = {
                        ((p as *mut libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *mut ::libc::c_void)
                    };
                    let mut __tmp_27 = { ((&mut lane as *mut i64) as *const ::libc::c_void) };
                    if (::std::mem::size_of::<i64>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_27),
                            (__tmp_26),
                            (::std::mem::size_of::<i64>()),
                        )
                    }
                    (__tmp_26)
                };
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm512_maskz_loadu_pd_17(
    mut mask: u8,
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    return _mm512_mask_loadu_pd_3(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setzero_pd())),
        mask,
        p,
    );
}
pub unsafe fn _mm256_mask_compressstoreu_epi32_18(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
    >((value).clone());
    let mut next: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: i32 = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_28 = {
                            ((p as *mut libc::c_char).offset(
                                ((next.postfix_inc() as usize)
                                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_29 = { ((&mut lane as *mut i32) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_29),
                                (__tmp_28),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_28)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_load_epi32_19(
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_30 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (p),
                (__tmp_30),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_30)
    };
    return value;
}
pub unsafe fn _mm_mask_load_pd_20(
    mut other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut mask: u8,
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (other).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f64 = 0_f64;
                    {
                        let mut __tmp_31 = { ((&mut lane as *mut f64) as *mut ::libc::c_void) };
                        let mut __tmp_32 = {
                            ((p as *const libc::c_char).offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ) as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_32),
                                (__tmp_31),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_31)
                    };
                    result.lanes[(i) as usize] = lane;
                }
            }
            i.prefix_inc();
        }
    }
    return (result).clone();
}
pub unsafe fn _mm_mask_cvtusepi64_storeu_epi8_21(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_cvtusepi64_epi8(((value).clone()).into())
        )));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: libc::c_char = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_33 = {
                            ((p as *mut libc::c_char).offset(
                                ((i as usize)
                                    .wrapping_mul((::std::mem::size_of::<libc::c_char>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_34 =
                            { ((&mut lane as *mut libc::c_char) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<libc::c_char>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_34),
                                (__tmp_33),
                                (::std::mem::size_of::<libc::c_char>()),
                            )
                        }
                        (__tmp_33)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm256_mask_i64scatter_pd_22(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) {
    let mut lanes: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> = (value).clone();
    let mut indices: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: f64 = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_35 = {
                            ((p as *mut libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *mut ::libc::c_void)
                        };
                        let mut __tmp_36 = { ((&mut lane as *mut f64) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<f64>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_36),
                                (__tmp_35),
                                (::std::mem::size_of::<f64>()),
                            )
                        }
                        (__tmp_35)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_mmask_i64gather_epi32_23(
    mut other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: u8,
    mut index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: *const ::libc::c_void,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>>::from_first([0]);
    let mut others: ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16> = ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
    >((other).clone());
    let mut indices: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (index).clone();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (2)) {
            'for_body: {
                let mut lane: i32 = others.lanes[(i) as usize];
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    {
                        let mut __tmp_37 = { ((&mut lane as *mut i32) as *mut ::libc::c_void) };
                        let mut __tmp_38 = {
                            ((p as *const libc::c_char)
                                .offset(((indices.lanes[(i) as usize]) * (scale as i64)) as isize)
                                as *const ::libc::c_void)
                        };
                        if (::std::mem::size_of::<i32>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_38),
                                (__tmp_37),
                                (::std::mem::size_of::<i32>()),
                            )
                        }
                        (__tmp_37)
                    };
                }
                result.lanes[(i) as usize] = lane;
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((result).clone());
}
pub unsafe fn _mm_maskz_load_pd_24(
    mut mask: u8,
    mut p: *const ::libc::c_void,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return _mm_mask_load_pd_20(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_pd())),
        mask,
        p,
    );
}
pub unsafe fn _kortest_mask32_u8_25(mut a: u32, mut b: u32, mut ones: *mut u8) -> u8 {
    let mut any: u32 = ((a) | (b));
    (*ones) = ((((any) == (-1_i32 as u32)) as i32) as u8);
    return ((((any) == (0_u32)) as i32) as u8);
}
pub unsafe fn _ktest_mask8_u8_26(mut a: u8, mut b: u8, mut and_not: *mut u8) -> u8 {
    (*and_not) = (((((((!(a as i32)) & (b as i32)) as u8) as i32) == (0)) as i32) as u8);
    return (((((((a as i32) & (b as i32)) as u8) as i32) == (0)) as i32) as u8);
}
pub unsafe fn _store_mask8_27(mut p: *mut u8, mut mask: u8) {
    (*p) = mask;
}
pub unsafe fn _mm_mask_cvtepi16_storeu_epi8_28(
    mut p: *mut ::libc::c_void,
    mut mask: u8,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mut lanes: ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[libc::c_char; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_cvtepi16_epi8(((value).clone()).into())
        )));
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                if ((((mask as i32) >> (i)) & (1)) != 0) {
                    let mut lane: libc::c_char = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_39 = {
                            ((p as *mut libc::c_char).offset(
                                ((i as usize)
                                    .wrapping_mul((::std::mem::size_of::<libc::c_char>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_40 =
                            { ((&mut lane as *mut libc::c_char) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<libc::c_char>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_40),
                                (__tmp_39),
                                (::std::mem::size_of::<libc::c_char>()),
                            )
                        }
                        (__tmp_39)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn _mm_storeu_epi8_29(
    mut p: *mut ::libc::c_void,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_41 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_41),
                (p),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (p)
    };
}
pub unsafe fn _mm256_mask_storeu_epi8_30(
    mut p: *mut ::libc::c_void,
    mut mask: u32,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mut lanes: ::libcc2rs::Vector<[libc::c_char; 32], ::libcc2rs::Align32> =
        ::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[libc::c_char; 32], ::libcc2rs::Align32>,
        >((value).clone());
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                if ((((mask) >> (i)) & (1_u32)) != 0) {
                    let mut lane: libc::c_char = lanes.lanes[(i) as usize];
                    {
                        let mut __tmp_42 = {
                            ((p as *mut libc::c_char).offset(
                                ((i as usize)
                                    .wrapping_mul((::std::mem::size_of::<libc::c_char>() as usize)))
                                    as isize,
                            ) as *mut ::libc::c_void)
                        };
                        let mut __tmp_43 =
                            { ((&mut lane as *mut libc::c_char) as *const ::libc::c_void) };
                        if (::std::mem::size_of::<libc::c_char>()) != 0 {
                            ::std::ptr::copy_nonoverlapping(
                                (__tmp_43),
                                (__tmp_42),
                                (::std::mem::size_of::<libc::c_char>()),
                            )
                        }
                        (__tmp_42)
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub static mut ints_31: std::cell::LazyCell<[i32; 256]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 256] });
pub static mut floats_32: std::cell::LazyCell<[f32; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_f32; 64] });
pub static mut doubles_33: std::cell::LazyCell<[f64; 64]> =
    std::cell::LazyCell::new(|| unsafe { [0_f64; 64] });
pub static mut mem_34: std::cell::LazyCell<[u8; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1024] });
pub unsafe fn hash_35(mut p: *const ::libc::c_void, mut n: u64) -> u64 {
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
pub unsafe fn I5_36(mut k: i32) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_44 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_45 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_45), (__tmp_44), (64_usize))
        }
        (__tmp_44)
    };
    return v;
}
pub unsafe fn I2_37(mut k: i32) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_46 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_47 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_47), (__tmp_46), (32_usize))
        }
        (__tmp_46)
    };
    return v;
}
pub unsafe fn I1_38(mut k: i32) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_48 = {
            ((&mut v as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_49 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_49), (__tmp_48), (16_usize))
        }
        (__tmp_48)
    };
    return v;
}
pub unsafe fn F5_39(mut k: i32) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_50 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_51 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_32))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_51), (__tmp_50), (64_usize))
        }
        (__tmp_50)
    };
    return v;
}
pub unsafe fn F2_40(mut k: i32) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_52 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_53 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_32))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_53), (__tmp_52), (32_usize))
        }
        (__tmp_52)
    };
    return v;
}
pub unsafe fn F1_41(mut k: i32) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_54 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_55 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut floats_32))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_55), (__tmp_54), (16_usize))
        }
        (__tmp_54)
    };
    return v;
}
pub unsafe fn D5_42(mut k: i32) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let mut v: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
        <::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>::default();
    {
        let mut __tmp_56 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_57 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_33))
                .as_mut_ptr()
                .offset(((k) * (3)) as isize) as *const ::libc::c_void)
        };
        if (64_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_57), (__tmp_56), (64_usize))
        }
        (__tmp_56)
    };
    return v;
}
pub unsafe fn D2_43(mut k: i32) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mut v: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default();
    {
        let mut __tmp_58 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_59 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_33))
                .as_mut_ptr()
                .offset(((k) * (5)) as isize)
                .offset((1) as isize) as *const ::libc::c_void)
        };
        if (32_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_59), (__tmp_58), (32_usize))
        }
        (__tmp_58)
    };
    return v;
}
pub unsafe fn D1_44(mut k: i32) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mut v: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_60 = {
            ((&mut v as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_61 = {
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_33))
                .as_mut_ptr()
                .offset(((k) * (7)) as isize)
                .offset((2) as isize) as *const ::libc::c_void)
        };
        if (16_usize) != 0 {
            ::std::ptr::copy_nonoverlapping((__tmp_61), (__tmp_60), (16_usize))
        }
        (__tmp_60)
    };
    return v;
}
pub unsafe fn init_45() {
    let mut x: u32 = 12345_u32;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (256)) {
            'for_body: {
                x = ((x).wrapping_mul((1664525_u32 as u32))).wrapping_add((1013904223_u32 as u32));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))[(i) as usize] =
                    (((x) ^ ((x) >> (13))) as i32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (64)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut floats_32))[(i) as usize] =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))[(i) as usize])
                        % (2000)) as f32)
                        / (16_f32));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut doubles_33))[(i) as usize] =
                    (((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))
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
                (*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))[(i) as usize] =
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut ints_31))
                        [((i) & (255)) as usize])
                        >> ((i) & (15))) as u8);
            }
            i.prefix_inc();
        }
    }
}
pub static mut out_46: std::cell::LazyCell<[u8; 1024]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 1024] });
pub static mut small32_47: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut small64_48: std::cell::LazyCell<[i64; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i64; 32] });
pub unsafe fn clear_49() {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..(::std::mem::size_of::<[u8; 1024]>()) {
            *byte_0.offset(offset as isize) = (90) as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
}
pub unsafe fn init2_50() {
    init_45();
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (32)) {
            'for_body: {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))[(i) as usize] =
                    (((i) * (7)) % (19));
                (*std::cell::LazyCell::force_mut(&mut *&raw mut small64_48))[(i) as usize] =
                    ((((i) * (5)) % (23)) as i64);
            }
            i.prefix_inc();
        }
    }
}
pub unsafe fn part0_51() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> = (_mm512_loadu_si512_2(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                .as_mut_ptr()
                .offset((67) as isize)) as *mut ::libc::c_void)
                .cast_const(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_loadu_si512".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> = (_mm512_maskz_loadu_pd_17(
            (181 as u8),
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                .as_mut_ptr()
                .offset((67) as isize)) as *mut ::libc::c_void)
                .cast_const(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_maskz_loadu_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = (_mm_load_epi32_19(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                .as_mut_ptr()
                .offset((64) as isize)) as *mut ::libc::c_void)
                .cast_const(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_load_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> = (_mm_maskz_load_pd_24(
            (181 as u8),
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                .as_mut_ptr()
                .offset((64) as isize)) as *mut ::libc::c_void)
                .cast_const(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_maskz_load_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    clear_49();
    _mm_storeu_epi8_29(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        I1_38(1),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm_storeu_epi8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm256_mask_storeu_epi8_30(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        2590726084_u32,
        I2_37(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm256_mask_storeu_epi8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm512_mask_store_pd_4(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        D5_42(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_mask_store_pd".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm512_store_epi64_5(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        I5_36(1),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_store_epi64".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm512_mask_cvtsepi64_storeu_epi8_6(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        I5_36(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_mask_cvtsepi64_storeu_epi8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm_mask_cvtusepi64_storeu_epi8_21(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        I1_38(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm_mask_cvtusepi64_storeu_epi8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm_mask_cvtepi16_storeu_epi8_28(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        I1_38(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm_mask_cvtepi16_storeu_epi8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (_kortest_mask32_u8_25(
            2590726083_u32,
            2590726084_u32,
            (*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_kortest_mask32_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_kortest_mask32_u8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u16 = (_load_mask16_7(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                .as_mut_ptr()
                .offset((8) as isize)) as *mut u16),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_load_mask16".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u16) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u16>() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    clear_49();
    _store_mask8_27(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((8) as isize)) as *mut u8),
        (182 as u8),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_store_mask8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm512_stream_ps_9(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        F5_39(1),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_stream_ps".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (_mm512_stream_load_si512_8(
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((64) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_stream_load_si512".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (_mm512_mask_expandloadu_ps_10(
                F5_39(0),
                (42678 as u16),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((67) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_expandloadu_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    clear_49();
    _mm256_mask_compressstoreu_epi32_18(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((67) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        I2_37(2),
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm256_mask_compressstoreu_epi32".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: u8 = (_ktest_mask8_u8_26(
            (181 as u8),
            (182 as u8),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr(),
        ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_ktest_mask8_u8".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_ as *mut u8) as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<u8>() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_ktest_mask8_u8".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
            (_mm_mmask_i64gather_epi32_23(
                I1_38(0),
                (182 as u8),
                _mm_loadu_si128_0(
                    ((((*std::cell::LazyCell::force_mut(&mut *&raw mut small64_48))
                        .as_mut_ptr()
                        .offset((3) as isize)) as *const ::libc::c_void)
                        as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
                ),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((64) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
                4,
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm_mmask_i64gather_epi32".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> =
            (_mm512_mask_i32gather_ps_11(
                F5_39(0),
                (42678 as u16),
                _mm512_loadu_si512_2(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))
                        .as_mut_ptr()
                        .offset((3) as isize)) as *const ::libc::c_void),
                ),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((64) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
                4,
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_i32gather_ps".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    clear_49();
    _mm512_i64scatter_epi64_12(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        _mm512_loadu_si512_2(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut small64_48))
                .as_mut_ptr()
                .offset((3) as isize)) as *const ::libc::c_void),
        ),
        I5_36(2),
        8,
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_i64scatter_epi64".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm256_mask_i64scatter_pd_22(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        _mm256_loadu_si256_1(
            ((((*std::cell::LazyCell::force_mut(&mut *&raw mut small64_48))
                .as_mut_ptr()
                .offset((3) as isize)) as *const ::libc::c_void)
                as *const ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        ),
        D2_43(3),
        8,
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm256_mask_i64scatter_pd".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> =
            (_mm512_i32logather_epi64_14(
                _mm512_loadu_si512_2(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))
                        .as_mut_ptr()
                        .offset((3) as isize)) as *const ::libc::c_void),
                ),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((64) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
                8,
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_i32logather_epi64".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut x_: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> =
            (_mm512_mask_i32logather_pd_13(
                D5_42(0),
                (182 as u8),
                _mm512_loadu_si512_2(
                    (((*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))
                        .as_mut_ptr()
                        .offset((3) as isize)) as *const ::libc::c_void),
                ),
                (((*std::cell::LazyCell::force_mut(&mut *&raw mut mem_34))
                    .as_mut_ptr()
                    .offset((64) as isize)) as *mut ::libc::c_void)
                    .cast_const(),
                8,
            ));
        libc::printf(
            (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
            (c"_mm512_mask_i32logather_pd".as_ptr().cast_mut()),
            ({
                let _p: *const ::libc::c_void = ((&mut x_
                    as *mut ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>)
                    as *const ::libc::c_void);
                let _n: u64 = (::std::mem::size_of::<
                    ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
                >() as u64);
                hash_35(_p, _n)
            }),
        );
    }
    clear_49();
    _mm512_i32loscatter_epi64_16(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        _mm512_loadu_si512_2(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))
                .as_mut_ptr()
                .offset((3) as isize)) as *const ::libc::c_void),
        ),
        I5_36(2),
        8,
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_i32loscatter_epi64".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
        }),
    );
    clear_49();
    _mm512_mask_i32loscatter_pd_15(
        (((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46))
            .as_mut_ptr()
            .offset((64) as isize)) as *mut ::libc::c_void),
        (182 as u8),
        _mm512_loadu_si512_2(
            (((*std::cell::LazyCell::force_mut(&mut *&raw mut small32_47))
                .as_mut_ptr()
                .offset((3) as isize)) as *const ::libc::c_void),
        ),
        D5_42(3),
        8,
    );
    libc::printf(
        (c"%s %llx\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (c"_mm512_mask_i32loscatter_pd".as_ptr().cast_mut()),
        ({
            let _p: *const ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut out_46)).as_mut_ptr()
                    as *const ::libc::c_void);
            let _n: u64 = (::std::mem::size_of::<[u8; 1024]>() as u64);
            hash_35(_p, _n)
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
        && (((::std::arch::is_x86_feature_detected!("avx512ifma") as bool) as i32) != 0))
    {
        libc::puts(((c"no AVX-512".as_ptr().cast_mut()).cast_const()));
        return 0;
    }
    init2_50();
    part0_51();
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const ints_31);
    std::cell::LazyCell::force(&*&raw const floats_32);
    std::cell::LazyCell::force(&*&raw const doubles_33);
    std::cell::LazyCell::force(&*&raw const mem_34);
    std::cell::LazyCell::force(&*&raw const out_46);
    std::cell::LazyCell::force(&*&raw const small32_47);
    std::cell::LazyCell::force(&*&raw const small64_48);
}
