#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn _mm_malloc_0(mut size: usize, mut align: usize) -> *mut ::libc::c_void {
    let mut result: *mut ::libc::c_void = std::ptr::null_mut();
    if ((align) < (::std::mem::size_of::<*mut ::libc::c_void>())) {
        align = ::std::mem::size_of::<*mut ::libc::c_void>();
    }
    return if (libc::posix_memalign((&mut result as *mut *mut ::libc::c_void), (align), (size))
        != 0)
    {
        std::ptr::null_mut()
    } else {
        result
    };
}
pub unsafe fn _mm_free_1(mut p: *mut ::libc::c_void) {
    c_free((p));
}
pub unsafe fn _mm_loadu_si128_2(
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
pub unsafe fn _mm_storeu_si128_3(
    mut p: *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    {
        let mut __tmp_2 = { (p as *mut ::libc::c_void) };
        let mut __tmp_3 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_3),
                (__tmp_2),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_2)
    };
}
pub unsafe fn _mm_loadu_ps_4(
    mut p: *const f32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mut result: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
    {
        let mut __tmp_4 = {
            ((&mut result as *mut ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>)
                as *mut ::libc::c_void)
        };
        let mut __tmp_5 = { (p as *const ::libc::c_void) };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_5),
                (__tmp_4),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
            )
        }
        (__tmp_4)
    };
    return result;
}
pub unsafe fn _mm_popcnt_u32_5(mut a: u32) -> i32 {
    return (a).count_ones() as i32;
}
pub unsafe fn _mm256_storeu_pd_6(
    mut p: *mut f64,
    mut value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_6 = { (p as *mut ::libc::c_void) };
        let mut __tmp_7 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_7),
                (__tmp_6),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_6)
    };
}
pub unsafe fn _mm256_store_ps_7(
    mut p: *mut f32,
    mut value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_8 = { (p as *mut ::libc::c_void) };
        let mut __tmp_9 = {
            ((&mut value as *mut ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_9),
                (__tmp_8),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_8)
    };
}
pub unsafe fn _mm256_storeu_si256_8(
    mut p: *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    {
        let mut __tmp_10 = { (p as *mut ::libc::c_void) };
        let mut __tmp_11 = {
            ((&mut value as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>)
                as *const ::libc::c_void)
        };
        if (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()) != 0 {
            ::std::ptr::copy_nonoverlapping(
                (__tmp_11),
                (__tmp_10),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
            )
        }
        (__tmp_10)
    };
}
pub unsafe fn _mm256_maskstore_ps_9(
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
pub unsafe fn _mm_i32gather_epi32_10(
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
                    let mut __tmp_12 = { ((&mut value as *mut i32) as *mut ::libc::c_void) };
                    let mut __tmp_13 = {
                        ((p as *const libc::c_char).offset(
                            ((indices.lanes[(i) as usize] as i64) * (scale as i64)) as isize,
                        ) as *const ::libc::c_void)
                    };
                    if (::std::mem::size_of::<i32>()) != 0 {
                        ::std::ptr::copy_nonoverlapping(
                            (__tmp_13),
                            (__tmp_12),
                            (::std::mem::size_of::<i32>()),
                        )
                    }
                    (__tmp_12)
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
pub unsafe fn _mulx_u64_11(mut a: u64, mut b: u64, mut high: *mut u64) -> u64 {
    let mut product: u128 = (a as u128).wrapping_mul((b as u128));
    (*high) = (((product) >> (64)) as u64);
    return (product as u64);
}
pub unsafe fn _addcarry_u32_12(mut carry: u8, mut a: u32, mut b: u32, mut result: *mut u32) -> u8 {
    let mut sum: u64 = ((a as u64).wrapping_add((b as u64)))
        .wrapping_add(((((carry as i32) != (0)) as i32) as u64));
    (*result) = (sum as u32);
    return (((sum) >> (32)) as u8);
}
pub unsafe fn show_13(
    mut name: *const libc::c_char,
    mut v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mut a: [i32; 4] = [0_i32; 4];
    _mm_storeu_si128_3(
        (a.as_mut_ptr() as *mut ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
        v,
    );
    libc::printf(
        (c"%s: %d %d %d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (name),
        (a[(0) as usize]),
        (a[(1) as usize]),
        (a[(2) as usize]),
        (a[(3) as usize]),
    );
}
pub unsafe fn dot_14(mut a: *const f32, mut b: *const f32, mut n: usize) -> f32 {
    let mut sum: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_ps()));
    let mut i: usize = 0_usize;
    'loop_: while (((i).wrapping_add(4_usize)) <= (n)) {
        'for_body: {
            sum = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
                ((sum).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mul_ps(
                    (_mm_loadu_ps_4(a.offset((i) as isize),)).into(),
                    (_mm_loadu_ps_4(b.offset((i) as isize),)).into()
                ))))
                .into()
            )));
        }
        i = (i).wrapping_add(4_usize);
    }
    let mut high: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((sum).clone()).into(),
            ((sum).clone()).into()
        )));
    sum = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
        ((sum).clone()).into(),
        ((high).clone()).into()
    )));
    sum = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ss(
        ((sum).clone()).into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_shuffle_ps(
            ((sum).clone()).into(),
            ((sum).clone()).into(),
            1
        ))))
        .into()
    )));
    let mut result: f32 = (::libcc2rs::simd!(_mm_cvtss_f32(((sum).clone()).into())) as f32);
    'loop_: while ((i) < (n)) {
        'for_body: {
            result += ((*a.offset((i) as isize)) * (*b.offset((i) as isize)));
        }
        i.prefix_inc();
    }
    return result;
}
pub unsafe fn length_15(mut s: *const libc::c_char) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while true {
        'for_body: {
            let mut chunk: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> = _mm_loadu_si128_2(
                ((s.offset((n) as isize))
                    as *const ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>),
            );
            let mut mask: i32 = (::libcc2rs::simd!(_mm_movemask_epi8(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmpeq_epi8(
                    ((chunk).clone()).into(),
                    (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into()
                ))))
                .into()
            )) as i32);
            if (mask != 0) {
                return (n).wrapping_add((((mask as u32).trailing_zeros() as i32) as usize));
            }
        }
        n = (n).wrapping_add(16_usize);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [f32; 10] = [0_f32; 10];
    let mut b: [f32; 10] = [0_f32; 10];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (10)) {
            'for_body: {
                {
                    a[(i) as usize] = (i as f32);
                    b[(i) as usize] = (((10) - (i)) as f32)
                };
            }
            i.prefix_inc();
        }
    }
    libc::printf(
        (c"%g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (dot_14(
            (a.as_mut_ptr()).cast_const(),
            (b.as_mut_ptr()).cast_const(),
            10_usize,
        ) as f64),
    );
    let mut text : [ libc::c_char ; 64] = std::mem::transmute(*b"how long is this text?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") ;
    libc::printf(
        (c"%zu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (length_15((text.as_mut_ptr()).cast_const())),
    );
    let mut v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi32(4, 3, 2, 1)));
    show_13((c"v".as_ptr().cast_mut()).cast_const(), v);
    show_13(
        (c"shuffle".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_shuffle_epi32(
            ((v).clone()).into(),
            27
        ))),
    );
    let mut n: i32 = 3;
    show_13(
        (c"shift".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_sll_epi32(
            ((v).clone()).into(),
            ::libcc2rs::simd!(_mm_cvtsi32_si128((n) as _))
        ))),
    );
    show_13(
        (c"shift2".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_srai_epi32(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(-64)))).into(),
            2
        ))),
    );
    show_13(
        (c"sum".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_epi32(
            ((v).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(-1)))).into()
        ))),
    );
    show_13(
        (c"unpack".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_epi16(
            ((v).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi16(1)))).into()
        ))),
    );
    show_13(
        (c"bytes".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_si128(((v).clone()).into(), 4))),
    );
    show_13(
        (c"max".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_max_epi32(
            ((v).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(2)))).into()
        ))),
    );
    show_13(
        (c"blend".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_blendv_epi8(
            ((v).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(9)))).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmpgt_epi32(
                ((v).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(2)))).into()
            ))))
            .into()
        ))),
    );
    libc::printf(
        (c"%d %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::simd!(_mm_extract_epi32(((v).clone()).into(), 2)) as i32),
        (::libcc2rs::simd!(_mm_cvtsi128_si32(((v).clone()).into())) as i32),
    );
    let mut w: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(1, 2, 3, 4, 5, 6, 7, 8)));
    w = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mullo_epi32(
        ((w).clone()).into(),
        ((w).clone()).into()
    )));
    w = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_permutevar8x32_epi32(
        ((w).clone()).into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0))))
            .into()
    )));
    let mut out: [i32; 8] = [0_i32; 8];
    _mm256_storeu_si256_8(
        (out.as_mut_ptr() as *mut ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>),
        w,
    );
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (8)) {
            'for_body: {
                libc::printf(
                    (c"%d ".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
                    (out[(i) as usize]),
                );
            }
            i.prefix_inc();
        }
    }
    libc::puts(((c"".as_ptr().cast_mut()).cast_const()));
    let mut d: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_fmadd_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd((2_f64) as _)))).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_pd(
                (1_f64) as _,
                (2_f64) as _,
                (3_f64) as _,
                (4_f64) as _
            ))))
            .into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd((0.5_f64) as _)))).into()
        )));
    let mut r: [f64; 4] = [0_f64; 4];
    _mm256_storeu_pd_6(r.as_mut_ptr(), d);
    libc::printf(
        (c"%g %g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r[(0) as usize]),
        (r[(1) as usize]),
        (r[(2) as usize]),
        (r[(3) as usize]),
    );
    let mut table: [i32; 16] = [0_i32; 16];
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (16)) {
            'for_body: {
                table[(i) as usize] = ((i) * (100));
            }
            i.prefix_inc();
        }
    }
    show_13(
        (c"gather".as_ptr().cast_mut()).cast_const(),
        _mm_i32gather_epi32_10(
            (table.as_mut_ptr()).cast_const(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_epi32(3, 1, 15, 7))),
            4,
        ),
    );
    let mut p: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_sqrt_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_pd((9_f64) as _, (16_f64) as _))))
                .into()
        )));
    libc::printf(
        (c"%g %g %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (p.lanes[(0) as usize]),
        (::libcc2rs::simd!(_mm_cvtsd_f64(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_pd(
                ((p).clone()).into(),
                ((p).clone()).into()
            ))))
            .into()
        )) as f64),
        (::libcc2rs::simd!(_mm_movemask_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmplt_pd(
                ((p).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd((3.5_f64) as _)))).into()
            ))))
            .into()
        )) as i32),
    );
    libc::printf(
        (c"%u %d %llu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (::libcc2rs::simd!(_mm_crc32_u8(0, 65)) as u32),
        (_mm_popcnt_u32_5(255_u32)),
        (::libcc2rs::simd!(_pext_u64(61680, 65280)) as u64),
    );
    let mut high: u64 = 0_u64;
    let mut low: u64 = _mulx_u64_11(((1_u64) << (63)), 6_u64, (&mut high as *mut u64));
    libc::printf(
        (c"%llu %llu\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (high),
        (low),
    );
    let mut sum: u32 = 0_u32;
    let mut carry: u8 = _addcarry_u32_12(1_u8, 4294967295_u32, 1_u32, (&mut sum as *mut u32));
    libc::printf(
        (c"%u %d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (sum),
        (carry as i32),
    );
    let mut key: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_aesenc_si128(
            ((v).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi8(7)))).into()
        )));
    show_13((c"aes".as_ptr().cast_mut()).cast_const(), key);
    show_13(
        (c"aligned".as_ptr().cast_mut()).cast_const(),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_alignr_epi8(
            ((v).clone()).into(),
            ((v).clone()).into(),
            8
        ))),
    );
    let mut m: *mut f32 = (_mm_malloc_0(64_usize, 32_usize) as *mut f32);
    _mm256_store_ps_7(
        m,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps((1.5_f32) as _))),
    );
    _mm256_maskstore_ps_9(
        m,
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(
            -1, 0, 0, 0, 0, 0, 0, -1
        ))),
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setzero_ps())),
    );
    libc::printf(
        (c"%g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        ((*m.offset((0) as isize)) as f64),
        ((*m.offset((1) as isize)) as f64),
        ((*m.offset((7) as isize)) as f64),
    );
    _mm_free_1((m as *mut ::libc::c_void));
    libc::printf(
        (c"%d\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (((((::std::arch::is_x86_feature_detected!("sse2")) as bool) as i32) != (0)) as i32),
    );
    {
        {
            let _ = ((text).as_mut_ptr() as *const ::libc::c_void);
        }
    };
    ::libcc2rs::simd!(_mm_pause());
    ::libcc2rs::simd!(_mm_sfence());
    let mut r0: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
            (1_f32) as _,
            (2_f32) as _,
            (3_f32) as _,
            (4_f32) as _
        )));
    let mut r1: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_ps(
            (5_f32) as _,
            (6_f32) as _,
            (7_f32) as _,
            (8_f32) as _
        )));
    let mut r2: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = r0;
    let mut r3: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> = r1;
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let mut tmp3: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
        let mut tmp2: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
        let mut tmp1: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
        let mut tmp0: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> =
            <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default();
        tmp0 = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_ps(
            ((r0).clone()).into(),
            ((r1).clone()).into()
        )));
        tmp2 = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_ps(
            ((r2).clone()).into(),
            ((r3).clone()).into()
        )));
        tmp1 = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_ps(
            ((r0).clone()).into(),
            ((r1).clone()).into()
        )));
        tmp3 = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_ps(
            ((r2).clone()).into(),
            ((r3).clone()).into()
        )));
        (r0) = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movelh_ps(
            ((tmp0).clone()).into(),
            ((tmp2).clone()).into()
        )));
        (r1) = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((tmp2).clone()).into(),
            ((tmp0).clone()).into()
        )));
        (r2) = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movelh_ps(
            ((tmp1).clone()).into(),
            ((tmp3).clone()).into()
        )));
        (r3) = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((tmp3).clone()).into(),
            ((tmp1).clone()).into()
        )));
    }
    libc::printf(
        (c"%g %g %g\n".as_ptr().cast_mut()).cast_const() as *const libc::c_char,
        (r0.lanes[(1) as usize] as f64),
        (r1.lanes[(0) as usize] as f64),
        (r3.lanes[(3) as usize] as f64),
    );
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {}
