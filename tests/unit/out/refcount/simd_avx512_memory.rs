extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn _mm_loadu_si128_0(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_0 = { (result.as_pointer()).to_any() };
        (__tmp_0).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_0).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_loadu_si256_1(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_1 = { (result.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_1).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm512_loadu_si512_2(mut p: AnyPtr) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_2 = { (value.as_pointer()).to_any() };
        (__tmp_2).memcpy(
            &(p),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
        );
        ((__tmp_2).clone())
    };
    return (*value.borrow()).clone();
}
pub fn _mm512_mask_loadu_pd_3(
    other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let other: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(other));
    let result: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_3 = { (lane.as_pointer()).to_any() };
                        (__tmp_3).memcpy(
                            &((p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ))
                            .to_any()),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_3).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm512_mask_store_pd_4(
    mut p: AnyPtr,
    mut mask: u8,
    value: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f64> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_4 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_4).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_4).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm512_store_epi64_5(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
        );
        ((p).clone())
    };
}
pub fn _mm512_mask_cvtsepi64_storeu_epi8_6(
    mut p: AnyPtr,
    mut mask: u8,
    value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm512_cvtsepi64_epi8(((*value.borrow()).clone()).into())),
        ))));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<i8> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_5 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<i8>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_5).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<i8>()),
                        );
                        ((__tmp_5).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _load_mask16_7(mut p: Ptr<u16>) -> u16 {
    return (p.read());
}
pub fn _mm512_stream_load_si512_8(
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_6 = { (value.as_pointer()).to_any() };
        (__tmp_6).memcpy(
            &(p),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()),
        );
        ((__tmp_6).clone())
    };
    return (*value.borrow()).clone();
}
pub fn _mm512_stream_ps_9(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()),
        );
        ((p).clone())
    };
}
pub fn _mm512_mask_expandloadu_ps_10(
    other: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
    mut mask: u16,
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let other: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(other));
    let result: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let mut next: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f32> = Rc::new(RefCell::new(0_f32));
                    {
                        let mut __tmp_7 = { (lane.as_pointer()).to_any() };
                        (__tmp_7).memcpy(
                            &((p.reinterpret_cast::<i8>().offset(
                                ((next.postfix_inc() as usize)
                                    .wrapping_mul((::std::mem::size_of::<f32>() as usize)))
                                    as isize,
                            ))
                            .to_any()),
                            (::std::mem::size_of::<f32>()),
                        );
                        ((__tmp_7).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm512_mask_i32gather_ps_11(
    other: ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>,
    mut mask: u16,
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: AnyPtr,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let other: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 16],
            ::libcc2rs::Align64,
        >>::from_first([0_f32])));
    let others: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
            ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                let lane: Value<f32> =
                    Rc::new(RefCell::new((*others.borrow()).lanes[(i) as usize]));
                if ((((mask as i32) >> i) & 1) != 0) {
                    {
                        let mut __tmp_8 = { (lane.as_pointer()).to_any() };
                        (__tmp_8).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f32>()),
                        );
                        ((__tmp_8).clone())
                    };
                }
                (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm512_i64scatter_epi64_12(
    mut p: AnyPtr,
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let lane: Value<i64> = Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                {
                    let mut __tmp_9 = {
                        (p.reinterpret_cast::<i8>().offset(
                            ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                        ))
                        .to_any()
                    };
                    (__tmp_9).memcpy(
                        &((lane.as_pointer()).to_any()),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_9).clone())
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm512_mask_i32logather_pd_13(
    other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: AnyPtr,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let other: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 8],
            ::libcc2rs::Align64,
        >>::from_first([0_f64])));
    let others: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
            ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let lane: Value<f64> =
                    Rc::new(RefCell::new((*others.borrow()).lanes[(i) as usize]));
                if ((((mask as i32) >> i) & 1) != 0) {
                    {
                        let mut __tmp_10 = { (lane.as_pointer()).to_any() };
                        (__tmp_10).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_10).clone())
                    };
                }
                (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm512_i32logather_epi64_14(
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut p: AnyPtr,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 8],
            ::libcc2rs::Align64,
        >>::from_first([0_i64])));
    let indices: Value<::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
            ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let lane: Value<i64> = Rc::new(RefCell::new(0_i64));
                {
                    let mut __tmp_11 = { (lane.as_pointer()).to_any() };
                    (__tmp_11).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_11).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm512_mask_i32loscatter_pd_15(
    mut p: AnyPtr,
    mut mask: u8,
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    value: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let value: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
            ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f64> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_12 = {
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_12).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_12).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm512_i32loscatter_epi64_16(
    mut p: AnyPtr,
    index: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    value: ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
    mut scale: i32,
) {
    let index: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(index));
    let value: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>,
            ::libcc2rs::Vector<[i32; 16], ::libcc2rs::Align64>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let lane: Value<i64> = Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                {
                    let mut __tmp_13 = {
                        (p.reinterpret_cast::<i8>().offset(
                            (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                as isize,
                        ))
                        .to_any()
                    };
                    (__tmp_13).memcpy(
                        &((lane.as_pointer()).to_any()),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_13).clone())
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm512_maskz_loadu_pd_17(
    mut mask: u8,
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    return ({
        _mm512_mask_loadu_pd_3(
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setzero_pd())),
            mask,
            p,
        )
    });
}
pub fn _mm256_mask_compressstoreu_epi32_18(
    mut p: AnyPtr,
    mut mask: u8,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*value.borrow()).clone())));
    let mut next: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<i32> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_14 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((next.postfix_inc() as usize)
                                    .wrapping_mul((::std::mem::size_of::<i32>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_14).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_14).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_load_epi32_19(mut p: AnyPtr) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_15 = { (value.as_pointer()).to_any() };
        (__tmp_15).memcpy(
            &(p),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_15).clone())
    };
    return (*value.borrow()).clone();
}
pub fn _mm_mask_load_pd_20(
    other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut mask: u8,
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_16 = { (lane.as_pointer()).to_any() };
                        (__tmp_16).memcpy(
                            &((p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<f64>() as usize)))
                                    as isize,
                            ))
                            .to_any()),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_16).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_cvtusepi64_storeu_epi8_21(
    mut p: AnyPtr,
    mut mask: u8,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_cvtusepi64_epi8(((*value.borrow()).clone()).into())),
        ))));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<i8> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_17 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<i8>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_17).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<i8>()),
                        );
                        ((__tmp_17).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm256_mask_i64scatter_pd_22(
    mut p: AnyPtr,
    mut mask: u8,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<f64> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_18 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_18).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_18).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_mmask_i64gather_epi32_23(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut mask: u8,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: AnyPtr,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0])));
    let others: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*other.borrow()).clone())));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let lane: Value<i32> =
                    Rc::new(RefCell::new((*others.borrow()).lanes[(i) as usize]));
                if ((((mask as i32) >> i) & 1) != 0) {
                    {
                        let mut __tmp_19 = { (lane.as_pointer()).to_any() };
                        (__tmp_19).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_19).clone())
                    };
                }
                (*result.borrow_mut()).lanes[(i) as usize] = { (*lane.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mm_maskz_load_pd_24(
    mut mask: u8,
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ({
        _mm_mask_load_pd_20(
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_pd())),
            mask,
            p,
        )
    });
}
pub fn _kortest_mask32_u8_25(mut a: u32, mut b: u32, mut ones: Ptr<u8>) -> u8 {
    let mut any: u32 = (a | b);
    ones.write((((any == (-1_i32 as u32)) as i32) as u8));
    return (((any == 0_u32) as i32) as u8);
}
pub fn _ktest_mask8_u8_26(mut a: u8, mut b: u8, mut and_not: Ptr<u8>) -> u8 {
    and_not.write(((((((!(a as i32) & (b as i32)) as u8) as i32) == 0) as i32) as u8));
    return (((((((a as i32) & (b as i32)) as u8) as i32) == 0) as i32) as u8);
}
pub fn _store_mask8_27(mut p: Ptr<u8>, mut mask: u8) {
    p.write(mask);
}
pub fn _mm_mask_cvtepi16_storeu_epi8_28(
    mut p: AnyPtr,
    mut mask: u8,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>,
        >(::libcc2rs::Vector::from(
            ::libcc2rs::simd!(_mm_cvtepi16_epi8(((*value.borrow()).clone()).into())),
        ))));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((((mask as i32) >> i) & 1) != 0) {
                    let lane: Value<i8> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_20 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<i8>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_20).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<i8>()),
                        );
                        ((__tmp_20).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_storeu_epi8_29(mut p: AnyPtr, value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((p).clone())
    };
}
pub fn _mm256_mask_storeu_epi8_30(
    mut p: AnyPtr,
    mut mask: u32,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i8; 32], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i8; 32], ::libcc2rs::Align32>,
        >((*value.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 32) {
            'for_body: {
                if (((mask >> i) & 1_u32) != 0) {
                    let lane: Value<i8> =
                        Rc::new(RefCell::new((*lanes.borrow()).lanes[(i) as usize]));
                    {
                        let mut __tmp_21 = {
                            (p.reinterpret_cast::<i8>().offset(
                                ((i as usize).wrapping_mul((::std::mem::size_of::<i8>() as usize)))
                                    as isize,
                            ))
                            .to_any()
                        };
                        (__tmp_21).memcpy(
                            &((lane.as_pointer()).to_any()),
                            (::std::mem::size_of::<i8>()),
                        );
                        ((__tmp_21).clone())
                    };
                }
            }
            i.prefix_inc();
        }
    }
}
thread_local!(
    pub static ints_31: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..256).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
);
thread_local!(
    pub static floats_32: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_f32).collect::<Box<[f32]>>()));
);
thread_local!(
    pub static doubles_33: Value<Box<[f64]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_f64).collect::<Box<[f64]>>()));
);
thread_local!(
    pub static mem_34: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_u8).collect::<Box<[u8]>>()));
);
pub fn hash_35(mut p: AnyPtr, mut n: u64) -> u64 {
    let mut b: Ptr<u8> = p.reinterpret_cast::<u8>();
    let mut h: u64 = 1469598103934665603_u64;
    {
        let mut i: u64 = 0_u64;
        'loop_: while (i < n) {
            'for_body: {
                h ^= ((elem!(b, i).read()) as u64);
                h = { (h).wrapping_mul((1099511628211_u64 as u64)) };
            }
            i.prefix_inc();
        }
    }
    return h;
}
pub fn I5_36(mut k: i32) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_22 = { (v.as_pointer()).to_any() };
        (__tmp_22).memcpy(
            &((ints_31.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_22).clone())
    };
    return (*v.borrow()).clone();
}
pub fn I2_37(mut k: i32) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_23 = { (v.as_pointer()).to_any() };
        (__tmp_23).memcpy(
            &((ints_31
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_23).clone())
    };
    return (*v.borrow()).clone();
}
pub fn I1_38(mut k: i32) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_24 = { (v.as_pointer()).to_any() };
        (__tmp_24).memcpy(
            &((ints_31
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_24).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F5_39(mut k: i32) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_25 = { (v.as_pointer()).to_any() };
        (__tmp_25).memcpy(
            &((floats_32.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_25).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F2_40(mut k: i32) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_26 = { (v.as_pointer()).to_any() };
        (__tmp_26).memcpy(
            &((floats_32
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_26).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F1_41(mut k: i32) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_27 = { (v.as_pointer()).to_any() };
        (__tmp_27).memcpy(
            &((floats_32
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_27).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D5_42(mut k: i32) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_28 = { (v.as_pointer()).to_any() };
        (__tmp_28).memcpy(
            &((doubles_33.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_28).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D2_43(mut k: i32) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_29 = { (v.as_pointer()).to_any() };
        (__tmp_29).memcpy(
            &((doubles_33
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_29).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D1_44(mut k: i32) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_30 = { (v.as_pointer()).to_any() };
        (__tmp_30).memcpy(
            &((doubles_33
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_30).clone())
    };
    return (*v.borrow()).clone();
}
pub fn init_45() {
    let mut x: u32 = 12345_u32;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 256) {
            'for_body: {
                x = ((x).wrapping_mul((1664525_u32 as u32))).wrapping_add((1013904223_u32 as u32));
                (*ints_31.with(Value::clone).borrow_mut())[(i) as usize] = ((x ^ (x >> 13)) as i32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 64) {
            'for_body: {
                (*floats_32.with(Value::clone).borrow_mut())[(i) as usize] = (((({
                    let __idx0 = (i) as usize;
                    ints_31.with(|rc| rc.borrow()[__idx0])
                }) % 2000)
                    as f32)
                    / 16_f32);
                (*doubles_33.with(Value::clone).borrow_mut())[(i) as usize] = (((({
                    let __idx0 = (i + 64) as usize;
                    ints_31.with(|rc| rc.borrow()[__idx0])
                }) % 3000)
                    as f64)
                    / 32_f64);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 1024) {
            'for_body: {
                (*mem_34.with(Value::clone).borrow_mut())[(i) as usize] = ((({
                    let __idx0 = (i & 255) as usize;
                    ints_31.with(|rc| rc.borrow()[__idx0])
                }) >> (i & 15))
                    as u8);
            }
            i.prefix_inc();
        }
    }
}
thread_local!(
    pub static out_46: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_u8).collect::<Box<[u8]>>()));
);
thread_local!(
    pub static small32_47: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
thread_local!(
    pub static small64_48: Value<Box<[i64]>> =
        Rc::new(RefCell::new((0..32).map(|_| 0_i64).collect::<Box<[i64]>>()));
);
pub fn clear_49() {
    {
        ((out_46.with(|v| v.decay())).to_any())
            .memset((90) as u8, (::std::mem::size_of::<[u8; 1024]>()));
        ((out_46.with(|v| v.decay())).to_any())
    };
}
pub fn init2_50() {
    ({ init_45() });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 32) {
            'for_body: {
                (*small32_47.with(Value::clone).borrow_mut())[(i) as usize] = ((i * 7) % 19);
                (*small64_48.with(Value::clone).borrow_mut())[(i) as usize] =
                    (((i * 5) % 23) as i64);
            }
            i.prefix_inc();
        }
    }
}
pub fn part0_51() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({ _mm512_loadu_si512_2((mem_34.with(|v| v.decay()).offset((67) as isize)).to_any()) }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_loadu_si512"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_maskz_loadu_pd_17(
                    (181 as u8),
                    (mem_34.with(|v| v.decay()).offset((67) as isize)).to_any(),
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_loadu_pd"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({ _mm_load_epi32_19((mem_34.with(|v| v.decay()).offset((64) as isize)).to_any()) }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_load_epi32"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_maskz_load_pd_24(
                    (181 as u8),
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_load_pd"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    ({ clear_49() });
    ({
        _mm_storeu_epi8_29(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            ({ I1_38(1) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm_storeu_epi8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm256_mask_storeu_epi8_30(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            2590726084_u32,
            ({ I2_37(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm256_mask_storeu_epi8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm512_mask_store_pd_4(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            (182 as u8),
            ({ D5_42(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_mask_store_pd"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm512_store_epi64_5(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            ({ I5_36(1) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_store_epi64"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm512_mask_cvtsepi64_storeu_epi8_6(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            (182 as u8),
            ({ I5_36(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_mask_cvtsepi64_storeu_epi8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm_mask_cvtusepi64_storeu_epi8_21(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            (182 as u8),
            ({ I1_38(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm_mask_cvtusepi64_storeu_epi8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm_mask_cvtepi16_storeu_epi8_28(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            (182 as u8),
            ({ I1_38(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm_mask_cvtepi16_storeu_epi8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            ({ _kortest_mask32_u8_25(2590726083_u32, 2590726084_u32, out_46.with(|v| v.decay())) }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kortest_mask32_u8"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_kortest_mask32_u8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            ({
                _load_mask16_7(
                    (mem_34.with(|v| v.decay()).offset((8) as isize)).reinterpret_cast::<u16>(),
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_load_mask16"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    ({ clear_49() });
    ({
        _store_mask8_27(
            (out_46.with(|v| v.decay()).offset((8) as isize)).reinterpret_cast::<u8>(),
            (182 as u8),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_store_mask8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm512_stream_ps_9(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            ({ F5_39(1) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_stream_ps"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_stream_load_si512_8(
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_stream_load_si512"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_mask_expandloadu_ps_10(
                    ({ F5_39(0) }),
                    (42678 as u16),
                    (mem_34.with(|v| v.decay()).offset((67) as isize)).to_any(),
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_expandloadu_ps"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    ({ clear_49() });
    ({
        _mm256_mask_compressstoreu_epi32_18(
            (out_46.with(|v| v.decay()).offset((67) as isize)).to_any(),
            (182 as u8),
            ({ I2_37(2) }),
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm256_mask_compressstoreu_epi32"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            ({ _ktest_mask8_u8_26((181 as u8), (182 as u8), out_46.with(|v| v.decay())) }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_ktest_mask8_u8"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_ktest_mask8_u8"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mmask_i64gather_epi32_23(
                    ({ I1_38(0) }),
                    (182 as u8),
                    ({
                        _mm_loadu_si128_0 ( (( small64_48.with(|v| v.decay()) . offset ( ( 3 ) as isize ) ) ).to_any() .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() , )
                    }),
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                    4,
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mmask_i64gather_epi32"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_mask_i32gather_ps_11(
                    ({ F5_39(0) }),
                    (42678 as u16),
                    ({
                        _mm512_loadu_si512_2(
                            (small32_47.with(|v| v.decay()).offset((3) as isize)).to_any(),
                        )
                    }),
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                    4,
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_i32gather_ps"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    ({ clear_49() });
    ({
        _mm512_i64scatter_epi64_12(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            ({
                _mm512_loadu_si512_2((small64_48.with(|v| v.decay()).offset((3) as isize)).to_any())
            }),
            ({ I5_36(2) }),
            8,
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_i64scatter_epi64"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm256_mask_i64scatter_pd_22(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            (182 as u8),
            ({
                _mm256_loadu_si256_1(
                    (small64_48.with(|v| v.decay()).offset((3) as isize))
                        .to_any()
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
                )
            }),
            ({ D2_43(3) }),
            8,
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm256_mask_i64scatter_pd"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_i32logather_epi64_14(
                    ({
                        _mm512_loadu_si512_2(
                            (small32_47.with(|v| v.decay()).offset((3) as isize)).to_any(),
                        )
                    }),
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                    8,
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_i32logather_epi64"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({
                _mm512_mask_i32logather_pd_13(
                    ({ D5_42(0) }),
                    (182 as u8),
                    ({
                        _mm512_loadu_si512_2(
                            (small32_47.with(|v| v.decay()).offset((3) as isize)).to_any(),
                        )
                    }),
                    (mem_34.with(|v| v.decay()).offset((64) as isize)).to_any(),
                    8,
                )
            }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_i32logather_pd"),
            ({
                hash_35(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    ({ clear_49() });
    ({
        _mm512_i32loscatter_epi64_16(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            ({
                _mm512_loadu_si512_2((small32_47.with(|v| v.decay()).offset((3) as isize)).to_any())
            }),
            ({ I5_36(2) }),
            8,
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_i32loscatter_epi64"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
    ({ clear_49() });
    ({
        _mm512_mask_i32loscatter_pd_15(
            (out_46.with(|v| v.decay()).offset((64) as isize)).to_any(),
            (182 as u8),
            ({
                _mm512_loadu_si512_2((small32_47.with(|v| v.decay()).offset((3) as isize)).to_any())
            }),
            ({ D5_42(3) }),
            8,
        )
    });
    printf!(
        b"%s %llx\n",
        Ptr::<i8>::from_string_literal(b"_mm512_mask_i32loscatter_pd"),
        ({
            hash_35(
                (out_46.with(|v| v.decay())).to_any(),
                (::std::mem::size_of::<[u8; 1024]>() as u64),
            )
        })
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    if !(((((::std::arch::is_x86_feature_detected!("avx512f")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512bw")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512cd")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512dq")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512vl")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512vbmi")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512vbmi2")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512bitalg")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512vnni")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512vpopcntdq")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("avx512ifma")) as bool) as i32) != 0))
    {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"no AVX-512")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => 0,
                false => -1,
            }
        };
        return 0;
    }
    ({ init2_50() });
    ({ part0_51() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ints_31.with(|_| ());
    let _ = floats_32.with(|_| ());
    let _ = doubles_33.with(|_| ());
    let _ = mem_34.with(|_| ());
    let _ = out_46.with(|_| ());
    let _ = small32_47.with(|_| ());
    let _ = small64_48.with(|_| ());
}
