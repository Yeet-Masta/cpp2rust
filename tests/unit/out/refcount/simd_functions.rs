extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn _mm_malloc_0(mut size: usize, mut align: usize) -> AnyPtr {
    let result: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
    if (align < 8usize) {
        align = 8usize;
    }
    return if (libcc2rs::c_posix_memalign((result.as_pointer()), (align), (size)) != 0) {
        AnyPtr::default()
    } else {
        (*result.borrow()).clone()
    };
}
pub fn _mm_free_1(mut p: AnyPtr) {
    libcc2rs::c_free(((p).clone()));
}
pub fn _mm_loadu_si128_2(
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
pub fn _mm_storeu_si128_3(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_1 = { (p).to_any() };
        (__tmp_1).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_1).clone())
    };
}
pub fn _mm_loadu_ps_4(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_2 = { (result.as_pointer()).to_any() };
        (__tmp_2).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((__tmp_2).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_popcnt_u32_5(mut a: u32) -> i32 {
    return (a).count_ones() as i32;
}
pub fn _mm256_storeu_pd_6(
    mut p: Ptr<f64>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_3 = { (p).to_any() };
        (__tmp_3).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_3).clone())
    };
}
pub fn _mm256_store_ps_7(
    mut p: Ptr<f32>,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_4 = { (p).to_any() };
        (__tmp_4).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((__tmp_4).clone())
    };
}
pub fn _mm256_storeu_si256_8(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_5 = { (p).to_any() };
        (__tmp_5).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_5).clone())
    };
}
pub fn _mm256_maskstore_ps_9(
    mut p: Ptr<f32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_i32gather_epi32_10(
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                {
                    let mut __tmp_6 = { (value.as_pointer()).to_any() };
                    (__tmp_6).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i32>()),
                    );
                    ((__tmp_6).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mulx_u64_11(mut a: u64, mut b: u64, mut high: Ptr<u64>) -> u64 {
    let mut product: u128 = (a as u128).wrapping_mul((b as u128));
    high.write(((product >> 64) as u64));
    return (product as u64);
}
pub fn _addcarry_u32_12(mut carry: u8, mut a: u32, mut b: u32, mut result: Ptr<u32>) -> u8 {
    let mut sum: u64 =
        ((a as u64).wrapping_add((b as u64))).wrapping_add(((((carry as i32) != 0) as i32) as u64));
    result.write((sum as u32));
    return ((sum >> 32) as u8);
}
pub fn show_13(mut name: Ptr<i8>, v: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let v: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(v));
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    ({
        _mm_storeu_si128_3(
            a.decay()
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { (*v.borrow()).clone() },
        )
    });
    printf!(
        b"%s: %d %d %d %d\n",
        (name).clone(),
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize],
        (*a.borrow())[(2) as usize],
        (*a.borrow())[(3) as usize]
    );
}
pub fn dot_14(mut a: Ptr<f32>, mut b: Ptr<f32>, mut n: usize) -> f32 {
    let sum: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_ps())),
    ));
    let mut i: usize = 0_usize;
    'loop_: while ((i).wrapping_add(4_usize) <= n) {
        'for_body: {
            let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
                ((*sum.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mul_ps(
                    ({ _mm_loadu_ps_4(a.offset((i) as isize),) }).into(),
                    ({ _mm_loadu_ps_4(b.offset((i) as isize),) }).into()
                ))))
                .into()
            )));
            (*sum.borrow_mut()) = __rhs;
        }
        i = { (i).wrapping_add(4_usize) };
    }
    let high: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((*sum.borrow()).clone()).into(),
            ((*sum.borrow()).clone()).into()
        ))),
    ));
    let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ps(
        ((*sum.borrow()).clone()).into(),
        ((*high.borrow()).clone()).into()
    )));
    (*sum.borrow_mut()) = __rhs;
    let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_ss(
        ((*sum.borrow()).clone()).into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_shuffle_ps(
            ((*sum.borrow()).clone()).into(),
            ((*sum.borrow()).clone()).into(),
            1
        ))))
        .into()
    )));
    (*sum.borrow_mut()) = __rhs;
    let mut result: f32 =
        (::libcc2rs::simd!(_mm_cvtss_f32(((*sum.borrow()).clone()).into())) as f32);
    'loop_: while (i < n) {
        'for_body: {
            result += ({ (elem!(a, i).read()) } * { (elem!(b, i).read()) });
        }
        i.prefix_inc();
    }
    return result;
}
pub fn length_15(mut s: Ptr<i8>) -> usize {
    let mut n: usize = 0_usize;
    'loop_: while true {
        'for_body: {
            let chunk: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(
                RefCell::new(
                    ({
                        _mm_loadu_si128_2 ( ( s . offset ( ( n ) as isize ) ) .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() , )
                    }),
                ),
            );
            let mut mask: i32 = (::libcc2rs::simd!(_mm_movemask_epi8(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmpeq_epi8(
                    ((*chunk.borrow()).clone()).into(),
                    (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setzero_si128()))).into()
                ))))
                .into()
            )) as i32);
            if (mask != 0) {
                return (n).wrapping_add((((mask as u32).trailing_zeros() as i32) as usize));
            }
        }
        n = { (n).wrapping_add(16_usize) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..10).map(|_| 0_f32).collect::<Box<[f32]>>()));
    let b: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..10).map(|_| 0_f32).collect::<Box<[f32]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 10) {
            'for_body: {
                {
                    (*a.borrow_mut())[(i) as usize] = (i as f32);
                    (*b.borrow_mut())[(i) as usize] = ((10 - i) as f32)
                };
            }
            i.prefix_inc();
        }
    }
    printf!(
        b"%g\n",
        (({ dot_14(a.decay(), b.decay(), 10_usize,) }) as f64)
    );
    let text : Value<Box<[ i8 ]> > = Rc::new(RefCell::new(i8::array_from_literal(b"how long is this text?\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0") )) ;
    printf!(b"%zu\n", ({ length_15(text.decay(),) }));
    let v: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi32(4, 3, 2, 1))),
    ));
    ({
        show_13(Ptr::<i8>::from_string_literal(b"v"), {
            (*v.borrow()).clone()
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"shuffle"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_shuffle_epi32(
                ((*v.borrow()).clone()).into(),
                27
            )))
        })
    });
    let mut n: i32 = 3;
    ({
        show_13(Ptr::<i8>::from_string_literal(b"shift"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_sll_epi32(
                ((*v.borrow()).clone()).into(),
                ::libcc2rs::simd!(_mm_cvtsi32_si128((n) as _))
            )))
        })
    });
    ({
        show_13(
            Ptr::<i8>::from_string_literal(b"shift2"),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_srai_epi32(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(-64)))).into(),
                2
            ))),
        )
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"sum"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_add_epi32(
                ((*v.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(-1)))).into()
            )))
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"unpack"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_epi16(
                ((*v.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi16(1)))).into()
            )))
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"bytes"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_slli_si128(
                ((*v.borrow()).clone()).into(),
                4
            )))
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"max"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_max_epi32(
                ((*v.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(2)))).into()
            )))
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"blend"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_blendv_epi8(
                ((*v.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(9)))).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmpgt_epi32(
                    ((*v.borrow()).clone()).into(),
                    (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi32(2)))).into()
                ))))
                .into()
            )))
        })
    });
    printf!(
        b"%d %d\n",
        { (::libcc2rs::simd!(_mm_extract_epi32(((*v.borrow()).clone()).into(), 2)) as i32) },
        (::libcc2rs::simd!(_mm_cvtsi128_si32(((*v.borrow()).clone()).into())) as i32)
    );
    let w: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(1, 2, 3, 4, 5, 6, 7, 8))),
    ));
    let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mullo_epi32(
        ((*w.borrow()).clone()).into(),
        ((*w.borrow()).clone()).into()
    )));
    (*w.borrow_mut()) = __rhs;
    let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_permutevar8x32_epi32(
        ((*w.borrow()).clone()).into(),
        (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(7, 6, 5, 4, 3, 2, 1, 0))))
            .into()
    )));
    (*w.borrow_mut()) = __rhs;
    let out: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..8).map(|_| 0_i32).collect::<Box<[i32]>>()));
    ({
        _mm256_storeu_si256_8(
            out.decay()
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
            { (*w.borrow()).clone() },
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                printf!(b"%d ", (*out.borrow())[(i) as usize]);
            }
            i.prefix_inc();
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let d: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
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
        ))),
    ));
    let r: Value<Box<[f64]>> = Rc::new(RefCell::new((0..4).map(|_| 0_f64).collect::<Box<[f64]>>()));
    ({ _mm256_storeu_pd_6(r.decay(), { (*d.borrow()).clone() }) });
    printf!(
        b"%g %g %g %g\n",
        (*r.borrow())[(0) as usize],
        (*r.borrow())[(1) as usize],
        (*r.borrow())[(2) as usize],
        (*r.borrow())[(3) as usize]
    );
    let table: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                (*table.borrow_mut())[(i) as usize] = (i * 100);
            }
            i.prefix_inc();
        }
    }
    ({
        show_13(
            Ptr::<i8>::from_string_literal(b"gather"),
            ({
                _mm_i32gather_epi32_10(
                    table.decay(),
                    ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_epi32(3, 1, 15, 7))),
                    4,
                )
            }),
        )
    });
    let p: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_sqrt_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_pd((9_f64) as _, (16_f64) as _))))
                .into()
        ))),
    ));
    printf!(
        b"%g %g %d\n",
        { (*p.borrow()).lanes[(0) as usize] },
        {
            (::libcc2rs::simd!(_mm_cvtsd_f64(
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_pd(
                    ((*p.borrow()).clone()).into(),
                    ((*p.borrow()).clone()).into()
                ))))
                .into()
            )) as f64)
        },
        (::libcc2rs::simd!(_mm_movemask_pd(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_cmplt_pd(
                ((*p.borrow()).clone()).into(),
                (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd((3.5_f64) as _)))).into()
            ))))
            .into()
        )) as i32)
    );
    printf!(
        b"%u %d %llu\n",
        (::libcc2rs::simd!(_mm_crc32_u8(0, 65)) as u32),
        ({ _mm_popcnt_u32_5(255_u32,) }),
        (::libcc2rs::simd!(_pext_u64(61680, 65280)) as u64)
    );
    let high: Value<u64> = Rc::new(RefCell::new(0_u64));
    let mut low: u64 = ({ _mulx_u64_11((1_u64 << 63), 6_u64, (high.as_pointer())) });
    printf!(b"%llu %llu\n", (*high.borrow()), low);
    let sum: Value<u32> = Rc::new(RefCell::new(0_u32));
    let mut carry: u8 = ({ _addcarry_u32_12(1_u8, 4294967295_u32, 1_u32, (sum.as_pointer())) });
    printf!(b"%u %d\n", (*sum.borrow()), (carry as i32));
    let key: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_aesenc_si128(
            ((*v.borrow()).clone()).into(),
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_epi8(7)))).into()
        ))),
    ));
    ({
        show_13(Ptr::<i8>::from_string_literal(b"aes"), {
            (*key.borrow()).clone()
        })
    });
    ({
        show_13(Ptr::<i8>::from_string_literal(b"aligned"), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_alignr_epi8(
                ((*v.borrow()).clone()).into(),
                ((*v.borrow()).clone()).into(),
                8
            )))
        })
    });
    let mut m: Ptr<f32> = ({ _mm_malloc_0(64_usize, 32_usize) }).reinterpret_cast::<f32>();
    ({
        _mm256_store_ps_7(
            (m).clone(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps((1.5_f32) as _))),
        )
    });
    ({
        _mm256_maskstore_ps_9(
            (m).clone(),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(
                -1, 0, 0, 0, 0, 0, 0, -1
            ))),
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setzero_ps())),
        )
    });
    printf!(
        b"%g %g %g\n",
        ((elem!(m, 0).read()) as f64),
        ((elem!(m, 1).read()) as f64),
        ((elem!(m, 7).read()) as f64)
    );
    ({ _mm_free_1((m).to_any()) });
    printf!(
        b"%d\n",
        (((((::std::arch::is_x86_feature_detected!("sse2")) as bool) as i32) != 0) as i32)
    );
    {
        {
            let _ = (text.decay()).to_any();
        }
    };
    ::libcc2rs::simd!(_mm_pause());
    ::libcc2rs::simd!(_mm_sfence());
    let r0: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_setr_ps((1_f32) as _, (2_f32) as _, (3_f32) as _, (4_f32) as _)
        ))));
    let r1: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::Vector::from(::libcc2rs::simd!(
            _mm_setr_ps((5_f32) as _, (6_f32) as _, (7_f32) as _, (8_f32) as _)
        ))));
    let r2: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*r0.borrow()).clone()));
    let r3: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*r1.borrow()).clone()));
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let tmp3: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
        let tmp2: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
        let tmp1: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
        let tmp0: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
            <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_ps(
            ((*r0.borrow()).clone()).into(),
            ((*r1.borrow()).clone()).into()
        )));
        (*tmp0.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpacklo_ps(
            ((*r2.borrow()).clone()).into(),
            ((*r3.borrow()).clone()).into()
        )));
        (*tmp2.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_ps(
            ((*r0.borrow()).clone()).into(),
            ((*r1.borrow()).clone()).into()
        )));
        (*tmp1.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_unpackhi_ps(
            ((*r2.borrow()).clone()).into(),
            ((*r3.borrow()).clone()).into()
        )));
        (*tmp3.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movelh_ps(
            ((*tmp0.borrow()).clone()).into(),
            ((*tmp2.borrow()).clone()).into()
        )));
        (*r0.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((*tmp2.borrow()).clone()).into(),
            ((*tmp0.borrow()).clone()).into()
        )));
        (*r1.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movelh_ps(
            ((*tmp1.borrow()).clone()).into(),
            ((*tmp3.borrow()).clone()).into()
        )));
        (*r2.borrow_mut()) = __rhs;
        let __rhs = ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_movehl_ps(
            ((*tmp3.borrow()).clone()).into(),
            ((*tmp1.borrow()).clone()).into()
        )));
        (*r3.borrow_mut()) = __rhs;
    }
    printf!(
        b"%g %g %g\n",
        ((*r0.borrow()).lanes[(1) as usize] as f64),
        ((*r1.borrow()).lanes[(0) as usize] as f64),
        ((*r3.borrow()).lanes[(3) as usize] as f64)
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {}
