extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn _mm512_mask_floor_pd_0(
    other: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
    mut mask: u8,
    a: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let other: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        Rc::new(RefCell::new(other));
    let a: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(a));
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_roundscale_pd(
        ((*other.borrow()).clone()).into(),
        (mask) as _,
        ((*a.borrow()).clone()).into(),
        1
    )));
}
pub fn _mm512_ceil_pd_1(
    a: ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>,
) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let a: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(a));
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_roundscale_pd(
        ((*a.borrow()).clone()).into(),
        2
    )));
}
thread_local!(
    pub static ints_2: Value<Box<[i32]>> = Rc::new(RefCell::new(
        (0..256).map(|_| 0_i32).collect::<Box<[i32]>>(),
    ));
);
thread_local!(
    pub static floats_3: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_f32).collect::<Box<[f32]>>()));
);
thread_local!(
    pub static doubles_4: Value<Box<[f64]>> =
        Rc::new(RefCell::new((0..64).map(|_| 0_f64).collect::<Box<[f64]>>()));
);
thread_local!(
    pub static mem_5: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..1024).map(|_| 0_u8).collect::<Box<[u8]>>()));
);
pub fn hash_6(mut p: AnyPtr, mut n: u64) -> u64 {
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
pub fn I5_7(mut k: i32) -> ::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_0 = { (v.as_pointer()).to_any() };
        (__tmp_0).memcpy(
            &((ints_2.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_0).clone())
    };
    return (*v.borrow()).clone();
}
pub fn I2_8(mut k: i32) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_1 = { (v.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((ints_2
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_1).clone())
    };
    return (*v.borrow()).clone();
}
pub fn I1_9(mut k: i32) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_2 = { (v.as_pointer()).to_any() };
        (__tmp_2).memcpy(
            &((ints_2
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_2).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F5_10(mut k: i32) -> ::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_3 = { (v.as_pointer()).to_any() };
        (__tmp_3).memcpy(
            &((floats_3.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_3).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F2_11(mut k: i32) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_4 = { (v.as_pointer()).to_any() };
        (__tmp_4).memcpy(
            &((floats_3
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_4).clone())
    };
    return (*v.borrow()).clone();
}
pub fn F1_12(mut k: i32) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_5 = { (v.as_pointer()).to_any() };
        (__tmp_5).memcpy(
            &((floats_3
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_5).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D5_13(mut k: i32) -> ::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64> {
    let v: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
        <Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>>>::default();
    {
        let mut __tmp_6 = { (v.as_pointer()).to_any() };
        (__tmp_6).memcpy(
            &((doubles_4.with(|v| v.decay()).offset((k * 3) as isize)).to_any()),
            (64_usize),
        );
        ((__tmp_6).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D2_14(mut k: i32) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let v: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_7 = { (v.as_pointer()).to_any() };
        (__tmp_7).memcpy(
            &((doubles_4
                .with(|v| v.decay())
                .offset((k * 5) as isize)
                .offset((1) as isize))
            .to_any()),
            (32_usize),
        );
        ((__tmp_7).clone())
    };
    return (*v.borrow()).clone();
}
pub fn D1_15(mut k: i32) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let v: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_8 = { (v.as_pointer()).to_any() };
        (__tmp_8).memcpy(
            &((doubles_4
                .with(|v| v.decay())
                .offset((k * 7) as isize)
                .offset((2) as isize))
            .to_any()),
            (16_usize),
        );
        ((__tmp_8).clone())
    };
    return (*v.borrow()).clone();
}
pub fn init_16() {
    let mut x: u32 = 12345_u32;
    {
        let mut i: i32 = 0;
        'loop_: while (i < 256) {
            'for_body: {
                x = ((x).wrapping_mul((1664525_u32 as u32))).wrapping_add((1013904223_u32 as u32));
                (*ints_2.with(Value::clone).borrow_mut())[(i) as usize] = ((x ^ (x >> 13)) as i32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 64) {
            'for_body: {
                (*floats_3.with(Value::clone).borrow_mut())[(i) as usize] = (((({
                    let __idx0 = (i) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) % 2000)
                    as f32)
                    / 16_f32);
                (*doubles_4.with(Value::clone).borrow_mut())[(i) as usize] = (((({
                    let __idx0 = (i + 64) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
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
                (*mem_5.with(Value::clone).borrow_mut())[(i) as usize] = ((({
                    let __idx0 = (i & 255) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) >> (i & 15))
                    as u8);
            }
            i.prefix_inc();
        }
    }
}
pub fn part0_17() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setzero_si512()))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_setzero_si512"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastd_epi32(
                ({ I1_9(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcastd_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastq_epi64(
                ({ I1_9(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcastq_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_set1_epi16(
                2590726083,
                (({
                    let __idx0 = (10) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_set1_epi16"),
            ({
                hash_6(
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
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_broadcastss_ps(
                ({ F5_10(0,) }).into(),
                42678,
                ({ F1_12(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_broadcastss_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_set4_ps(
                ({
                    let __idx0 = (1) as usize;
                    floats_3.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (2) as usize;
                    floats_3.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (3) as usize;
                    floats_3.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (4) as usize;
                    floats_3.with(|rc| rc.borrow()[__idx0])
                }) as _
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_set4_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setr4_pd(
                ({
                    let __idx0 = (1) as usize;
                    doubles_4.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (2) as usize;
                    doubles_4.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (3) as usize;
                    doubles_4.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (4) as usize;
                    doubles_4.with(|rc| rc.borrow()[__idx0])
                }) as _
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_setr4_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_castps256_ps512(
                ({ F2_11(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_castps256_ps512"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_int2mask(
                ({
                    let __idx0 = (9) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_int2mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask2int(42677)) as i32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask2int"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_zextsi128_si512(
                ({ I1_9(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_zextsi128_si512"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_and_epi32(
                ({ I1_9(0,) }).into(),
                182,
                ({ I1_9(2,) }).into(),
                ({ I1_9(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_and_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_andnot_epi64(
                181,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_andnot_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_or_pd(
                ({ D2_14(0,) }).into(),
                182,
                ({ D2_14(2,) }).into(),
                ({ D2_14(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_or_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_xor_ps(
                181,
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_xor_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_add_pd(
                181,
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_add_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_mul_epi32(
                ({ I2_8(0,) }).into(),
                182,
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_mul_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_sub_pd(
                181,
                ({ D2_14(1,) }).into(),
                ({ D2_14(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_sub_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_max_epu64(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_max_epu64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_min_epi16(
                ({ I5_7(0,) }).into(),
                2590726084,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_min_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_mullo_epi32(
                ({ I5_7(0,) }).into(),
                42678,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_mullo_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_mullox_epi64(
                ({ I5_7(0,) }).into(),
                182,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_mullox_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_sqrt_pd(
                ({ D1_15(0,) }).into(),
                182,
                ({ D1_15(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_sqrt_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_rsqrt14_pd(
                181,
                ({ D2_14(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_rsqrt14_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_rcp14_pd(({ D5_13(0,) }).into())))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_rcp14_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            ({ _mm512_mask_floor_pd_0(({ D5_13(0) }), (182 as u8), ({ D5_13(2) })) }),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_floor_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> =
            Rc::new(RefCell::new(({ _mm512_ceil_pd_1(({ D5_13(0) })) })));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_ceil_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_abs_epi64(
                181,
                ({ I2_8(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_abs_epi64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_div_ps(
                ({ F2_11(0,) }).into(),
                182,
                ({ F2_11(2,) }).into(),
                ({ F2_11(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_div_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_fmadd_ps(
                42677,
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into(),
                ({ F5_10(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_fmadd_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmadd_ss(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fmadd_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_fmsub_pd(
                ({ D5_13(0,) }).into(),
                182,
                ({ D5_13(2,) }).into(),
                ({ D5_13(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_fmsub_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsub_pd(
                ({ D5_13(0,) }).into(),
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask3_fmsub_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fnmadd_ps(
                181,
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into(),
                ({ F1_12(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_fnmadd_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmadd_ps(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fnmadd_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fnmsub_pd(
                181,
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_fnmsub_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmsub_pd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fnmsub_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fmaddsub_pd(
                181,
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_fmaddsub_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmaddsub_pd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fmaddsub_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_fmsubadd_pd(
                181,
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_fmsubadd_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fmsubadd_ps(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into(),
                184
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fmsubadd_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_permutex2var_epi32(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_permutex2var_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask2_permutex2var_pd(
                ({ D1_15(0,) }).into(),
                ({ I1_9(1,) }).into(),
                183,
                ({ D1_15(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask2_permutex2var_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_blend_epi16(
                2590726083,
                ({ I5_7(1,) }).into(),
                ({ I5_7(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_blend_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvttpd_epi32(
                ({ I2_8(0,) }).into(),
                182,
                ({ D5_13(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cvttpd_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtpd_ps(({ D5_13(0,) }).into())))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cvtpd_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtpslo_pd(
                ({ F5_10(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cvtpslo_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtpd_pslo(
                ({ F5_10(0,) }).into(),
                182,
                ({ D5_13(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cvtpd_pslo"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvtph_ps(({ I2_8(0,) }).into())))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cvtph_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_unpackhi_epi32(
                ({ I5_7(0,) }).into(),
                42678,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_unpackhi_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_unpacklo_pd(
                ({ D2_14(0,) }).into(),
                182,
                ({ D2_14(2,) }).into(),
                ({ D2_14(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_unpacklo_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new((::libcc2rs::simd!(_mm512_knot(42677)) as u16)));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_knot"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_rorv_epi64(
                ({ I5_7(0,) }).into(),
                182,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_rorv_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_rolv_epi32(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_rolv_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_slli_epi32(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_slli_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_srli_epi32(
                181,
                ({ I1_9(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_srli_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_mov_epi8(
                ({ I1_9(0,) }).into(),
                42678,
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_mov_epi8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_movedup_pd(
                ({ D5_13(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_movedup_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_getexp_ps(
                ({ F2_11(0,) }).into(),
                182,
                ({ F2_11(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_getexp_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new((::libcc2rs::simd!(_mm512_kmov(42677)) as u16)));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kmov"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
}
pub fn part1_18() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_sll_epi32(
                ({ I5_7(0,) }).into(),
                ({ I1_9(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_sll_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_sllv_epi32(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_sllv_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_sra_epi16(
                181,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_sra_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_srav_epi16(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_srav_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_srl_epi32(
                181,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_srl_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_srlv_epi16(
                ({ I2_8(0,) }).into(),
                42678,
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_srlv_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_permutevar_pd(
                ({ D5_13(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_permutevar_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_scalef_pd(
                ({ D1_15(0,) }).into(),
                182,
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_scalef_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_srai_epi16(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_srai_epi16"),
            ({
                hash_6(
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
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcast_f64x2(
                ({ D1_15(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcast_f64x2"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtsepi32_epi16(
                ({ I2_8(0,) }).into(),
                42678,
                ({ I5_7(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cvtsepi32_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_cvtusepi64_epi32(
                181,
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_cvtusepi64_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_permutexvar_pd(
                ({ I5_7(0,) }).into(),
                ({ D5_13(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_permutexvar_pd"),
            ({
                hash_6(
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
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kand(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kand"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kandn(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kandn"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kor(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kor"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kortestc(42677, 42678)) as i32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kortestc"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kortestz(42677, 42678)) as i32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kortestz"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kortestc_mask64_u8(
                11127083800942485380,
                11127083800942485381
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kortestc_mask64_u8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kortestz_mask32_u8(2590726083, 2590726084)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kortestz_mask32_u8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kunpackb(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kunpackb"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kxnor(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kxnor"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kxor(42677, 42678)) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kxor"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_cvtu64_mask64(
                (({
                    let __idx0 = (9) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as u64) as _
            )) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_cvtu64_mask64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_compress_epi64(
                ({ I1_9(0,) }).into(),
                182,
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_compress_epi64"),
            ({
                hash_6(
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
        let x_: Value<u32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm256_mask_test_epi8_mask(
                2590726083,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into()
            )) as u32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_test_epi8_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_testn_epi64_mask(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_testn_epi64_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_movehdup_ps(
                ({ F5_10(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_movehdup_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_moveldup_ps(
                ({ F5_10(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_moveldup_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_move_sd(
                181,
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_move_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_expand_ps(
                ({ F2_11(0,) }).into(),
                182,
                ({ F2_11(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_expand_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_set_epi16(
                (({
                    let __idx0 = (9) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (10) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (11) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (12) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (13) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (14) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (15) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (16) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (17) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (18) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (19) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (20) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (21) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (22) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (23) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (24) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (25) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (26) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (27) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (28) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (29) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (30) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (31) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (32) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (33) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (34) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (35) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (36) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (37) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (38) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (39) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _,
                (({
                    let __idx0 = (40) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as i16) as _
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_set_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_setr_epi32(
                ({
                    let __idx0 = (9) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (10) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (11) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (12) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (13) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (14) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (15) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (16) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (17) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (18) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (19) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (20) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (21) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (22) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (23) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _,
                ({
                    let __idx0 = (24) as usize;
                    ints_2.with(|rc| rc.borrow()[__idx0])
                }) as _
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_setr_epi32"),
            ({
                hash_6(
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
        let x_: Value<i16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm256_mask_reduce_add_epi16(42677, ({ I2_8(1,) }).into())) as i16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_reduce_add_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<f64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_reduce_mul_pd(({ D5_13(0,) }).into())) as f64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_reduce_mul_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<f64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm_mask_reduce_and_epi16(181, ({ I1_9(1,) }).into())) as i16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_reduce_and_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_reduce_or_epi64(({ I5_7(0,) }).into())) as i64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_reduce_or_epi64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_reduce_max_epu32(42677, ({ I5_7(1,) }).into())) as u32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_reduce_max_epu32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm_mask_reduce_min_epi16(181, ({ I1_9(1,) }).into())) as i16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_reduce_min_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_knot_mask32(2590726083)) as u32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_knot_mask32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kand_mask64(11127083800942485380, 11127083800942485381)) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kand_mask64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kandn_mask8(181, 182)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kandn_mask8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kor_mask32(2590726083, 2590726084)) as u32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kor_mask32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kxnor_mask64(11127083800942485380, 11127083800942485381)) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kxnor_mask64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kxor_mask8(181, 182)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kxor_mask8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_ktestc_mask16_u8(42677, 42678)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_ktestc_mask16_u8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_ktestz_mask8_u8(181, 182)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_ktestz_mask8_u8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kadd_mask64(11127083800942485380, 11127083800942485381)) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kadd_mask64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_packs_epi32(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_packs_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_packus_epi32(
                ({ I1_9(0,) }).into(),
                182,
                ({ I1_9(2,) }).into(),
                ({ I1_9(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_packus_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_adds_epi8(
                ({ I2_8(0,) }).into(),
                2590726084,
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_adds_epi8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_avg_epu8(
                42677,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_avg_epu8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_shuffle_epi8(
                42677,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_shuffle_epi8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_subs_epu8(
                ({ I5_7(0,) }).into(),
                11127083800942485381,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_subs_epu8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mulhrs_epi16(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mulhrs_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_mulhi_epu16(
                181,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_mulhi_epu16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maddubs_epi16(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maddubs_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_madd_epi16(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_madd_epi16"),
            ({
                hash_6(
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
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kunpackd(11127083800942485380, 11127083800942485381)) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kunpackd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_kunpackw(2590726083, 2590726084)) as u32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_kunpackw"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u32>() as u64),
                )
            })
        );
    }
}
pub fn part2_19() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_movepi8_mask(({ I5_7(0,) }).into())) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_movepi8_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_movm_epi16(42677)))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_movm_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastb_epi8(
                ({ I1_9(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcastb_epi8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastw_epi16(
                ({ I1_9(0,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcastw_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_sad_epu8(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_sad_epu8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_popcnt_epi32(
                42677,
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_popcnt_epi32"),
            ({
                hash_6(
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
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_bitshuffle_epi64_mask(
                11127083800942485380,
                ({ I5_7(1,) }).into(),
                ({ I5_7(2,) }).into()
            )) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_bitshuffle_epi64_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_conflict_epi64(
                ({ I1_9(0,) }).into(),
                182,
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_conflict_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_lzcnt_epi64(
                181,
                ({ I1_9(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_lzcnt_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_broadcastmb_epi64(181)))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_broadcastmb_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_broadcastmw_epi32(42677)))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_broadcastmw_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_dpbusd_epi32(
                ({ I1_9(0,) }).into(),
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_dpbusd_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_dpbusds_epi32(
                181,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into(),
                ({ I1_9(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_dpbusds_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_dpwssd_epi32(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_dpwssd_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_dpwssds_epi32(
                42677,
                ({ I5_7(1,) }).into(),
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_dpwssds_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_madd52hi_epu64(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into(),
                ({ I5_7(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_madd52hi_epu64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_madd52lo_epu64(
                ({ I2_8(0,) }).into(),
                182,
                ({ I2_8(2,) }).into(),
                ({ I2_8(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_madd52lo_epu64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_multishift_epi64_epi8(
                42677,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_multishift_epi64_epi8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_shldv_epi16(
                ({ I2_8(0,) }).into(),
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_shldv_epi16"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_shrdv_epi64(
                ({ I5_7(0,) }).into(),
                182,
                ({ I5_7(2,) }).into(),
                ({ I5_7(3,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_shrdv_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_aesenc_epi128(
                ({ I2_8(0,) }).into(),
                ({ I2_8(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_aesenc_epi128"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_aesdec_epi128(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_aesdec_epi128"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_aesenclast_epi128(
                ({ I2_8(0,) }).into(),
                ({ I2_8(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_aesenclast_epi128"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_aesdeclast_epi128(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_aesdeclast_epi128"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_gf2p8mul_epi8(
                ({ I1_9(0,) }).into(),
                ({ I1_9(1,) }).into()
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_gf2p8mul_epi8"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_max_round_ss(
                ({ F1_12(0,) }).into(),
                182,
                ({ F1_12(2,) }).into(),
                ({ F1_12(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_max_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_min_round_pd(
                181,
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_min_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_sqrt_round_ss(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_sqrt_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_add_round_sd(
                ({ D1_15(0,) }).into(),
                182,
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_add_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_sub_round_ps(
                42677,
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_sub_round_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mul_round_pd(
                ({ D5_13(0,) }).into(),
                ({ D5_13(1,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mul_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_div_round_ss(
                ({ F1_12(0,) }).into(),
                182,
                ({ F1_12(2,) }).into(),
                ({ F1_12(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_div_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_roundscale_sd(
                181,
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_roundscale_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_roundscale_round_pd(
                ({ D5_13(0,) }).into(),
                182,
                ({ D5_13(2,) }).into(),
                1,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_roundscale_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fmadd_round_sd(
                ({ D1_15(0,) }).into(),
                182,
                ({ D1_15(2,) }).into(),
                ({ D1_15(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_fmadd_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmadd_round_ps(
                ({ F5_10(0,) }).into(),
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into(),
                42680,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask3_fmadd_round_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_fmsub_round_pd(
                ({ D5_13(0,) }).into(),
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_fmsub_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fnmadd_round_ss(
                ({ F1_12(0,) }).into(),
                182,
                ({ F1_12(2,) }).into(),
                ({ F1_12(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_fnmadd_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmadd_round_ss(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                ({ F1_12(2,) }).into(),
                184,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fnmadd_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_fnmsub_round_sd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_fnmsub_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_fmaddsub_round_ps(
                ({ F5_10(0,) }).into(),
                42678,
                ({ F5_10(2,) }).into(),
                ({ F5_10(3,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_fmaddsub_round_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmaddsub_round_ps(
                ({ F5_10(0,) }).into(),
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into(),
                42680,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask3_fmaddsub_round_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_fmsubadd_round_pd(
                ({ D5_13(0,) }).into(),
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_fmsubadd_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsub_round_ps(
                ({ F5_10(0,) }).into(),
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into(),
                42680,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask3_fmsub_round_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask3_fmsubadd_round_pd(
                ({ D5_13(0,) }).into(),
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                184,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask3_fmsubadd_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask3_fnmsub_round_sd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                ({ D1_15(2,) }).into(),
                184,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask3_fnmsub_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_alignr_epi64(
                ({ I1_9(0,) }).into(),
                ({ I1_9(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_alignr_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_extracti32x4_epi32(
                181,
                ({ I2_8(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_extracti32x4_epi32"),
            ({
                hash_6(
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
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_cmp_round_ps_mask(
                ({ F5_10(0,) }).into(),
                ({ F5_10(1,) }).into(),
                1,
                8
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cmp_round_ps_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm256_mask_cmp_epu64_mask(
                181,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into(),
                1
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_cmp_epu64_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm256_cmpeq_epi16_mask(
                ({ I2_8(0,) }).into(),
                ({ I2_8(1,) }).into()
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_cmpeq_epi16_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_cmplt_ps_mask(
                42677,
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into()
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cmplt_ps_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_cmple_epi64_mask(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cmple_epi64_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_cmpunord_pd_mask(
                181,
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into()
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cmpunord_pd_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm256_cmpneq_epi64_mask(
                ({ I2_8(0,) }).into(),
                ({ I2_8(1,) }).into()
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_cmpneq_epi64_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_cmpnlt_ps_mask(
                42677,
                ({ F5_10(1,) }).into(),
                ({ F5_10(2,) }).into()
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cmpnlt_ps_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_cmpnle_ps_mask(
                ({ F5_10(0,) }).into(),
                ({ F5_10(1,) }).into()
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cmpnle_ps_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_cmpord_pd_mask(
                181,
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into()
            )) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cmpord_pd_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvtt_roundpd_epu32(
                ({ I2_8(0,) }).into(),
                182,
                ({ D5_13(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cvtt_roundpd_epu32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_cvt_roundpd_epi64(
                181,
                ({ D5_13(1,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_cvt_roundpd_epi64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
}
pub fn part3_20() {
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_cvt_roundps_ph(
                ({ F5_10(0,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cvt_roundps_ph"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_cvt_roundph_ps(
                ({ F5_10(0,) }).into(),
                42678,
                ({ I2_8(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_cvt_roundph_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_cmpge_epu8_mask(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into()
            )) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_cmpge_epu8_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm_mask_cmpgt_epi8_mask(
                42677,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into()
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_cmpgt_epi8_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_mask_rol_epi32(
                ({ I2_8(0,) }).into(),
                182,
                ({ I2_8(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_mask_rol_epi32"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_ror_epi64(
                181,
                ({ I2_8(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_ror_epi64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_fixupimm_round_sd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                ({ I1_9(2,) }).into(),
                1,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_fixupimm_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_fixupimm_pd(
                ({ D1_15(0,) }).into(),
                182,
                ({ D1_15(2,) }).into(),
                ({ I1_9(3,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_fixupimm_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_getexp_round_pd(
                181,
                ({ D5_13(1,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_getexp_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_getmant_round_ss(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                1,
                0,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_getmant_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_getmant_ps(
                ({ F5_10(0,) }).into(),
                42678,
                ({ F5_10(2,) }).into(),
                1,
                0
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_getmant_ps"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 16], ::libcc2rs::Align64>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<i32> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm_comi_round_ss(
                ({ F1_12(0,) }).into(),
                ({ F1_12(1,) }).into(),
                1,
                8
            )) as i32),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_comi_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<i32>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_ternarylogic_epi64(
                ({ I1_9(0,) }).into(),
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_ternarylogic_epi64"),
            ({
                hash_6(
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
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_permute_pd(
                181,
                ({ D1_15(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_permute_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_scalef_round_pd(
                181,
                ({ D5_13(1,) }).into(),
                ({ D5_13(2,) }).into(),
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_scalef_round_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_inserti64x2(
                ({ I2_8(0,) }).into(),
                ({ I1_9(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_inserti64x2"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_mask_permutex_epi64(
                ({ I5_7(0,) }).into(),
                182,
                ({ I5_7(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_permutex_epi64"),
            ({
                hash_6(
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
        let x_: Value<u8> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kshiftli_mask8(181, 1)) as u8),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kshiftli_mask8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u8>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u64> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_kshiftri_mask64(11127083800942485380, 1)) as u64),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_kshiftri_mask64"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u64>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_shufflehi_epi16(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_shufflehi_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_shufflelo_epi16(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_shufflelo_epi16"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_bslli_epi128(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_bslli_epi128"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_bsrli_epi128(
                ({ I5_7(0,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_bsrli_epi128"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_dbsad_epu8(
                42677,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_dbsad_epu8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_range_pd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_range_pd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_mask_range_round_ss(
                ({ F1_12(0,) }).into(),
                182,
                ({ F1_12(2,) }).into(),
                ({ F1_12(3,) }).into(),
                1,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_mask_range_round_ss"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[f64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_reduce_pd(
                181,
                ({ D5_13(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_reduce_pd"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_reduce_round_sd(
                ({ D1_15(0,) }).into(),
                ({ D1_15(1,) }).into(),
                1,
                8
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_reduce_round_sd"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<u16> = Rc::new(RefCell::new(
            (::libcc2rs::simd!(_mm512_mask_fpclass_ps_mask(
                42677,
                ({ F5_10(1,) }).into(),
                1
            )) as u16),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_mask_fpclass_ps_mask"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<u16>() as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_maskz_shldi_epi32(
                42677,
                ({ I5_7(1,) }).into(),
                ({ I5_7(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_maskz_shldi_epi32"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_shrdi_epi64(
                ({ I1_9(0,) }).into(),
                ({ I1_9(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_shrdi_epi64"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 8], ::libcc2rs::Align64>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm512_clmulepi64_epi128(
                ({ I5_7(0,) }).into(),
                ({ I5_7(1,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm512_clmulepi64_epi128"),
            ({
                hash_6(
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
        let x_: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_maskz_gf2p8affineinv_epi64_epi8(
                2590726083,
                ({ I2_8(1,) }).into(),
                ({ I2_8(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm256_maskz_gf2p8affineinv_epi64_epi8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()
                        as u64),
                )
            })
        );
    }
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        let x_: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            (::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_maskz_gf2p8affine_epi64_epi8(
                42677,
                ({ I1_9(1,) }).into(),
                ({ I1_9(2,) }).into(),
                1
            )))),
        ));
        printf!(
            b"%s %llx\n",
            Ptr::<i8>::from_string_literal(b"_mm_maskz_gf2p8affine_epi64_epi8"),
            ({
                hash_6(
                    (x_.as_pointer()).to_any(),
                    (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()
                        as u64),
                )
            })
        );
    }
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
        && ((((::std::arch::is_x86_feature_detected!("avx512ifma")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("gfni")) as bool) as i32) != 0)
        && ((((::std::arch::is_x86_feature_detected!("vpclmulqdq")) as bool) as i32) != 0))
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
    ({ init_16() });
    ({ part0_17() });
    ({ part1_18() });
    ({ part2_19() });
    ({ part3_20() });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = ints_2.with(|_| ());
    let _ = floats_3.with(|_| ());
    let _ = doubles_4.with(|_| ());
    let _ = mem_5.with(|_| ());
}
