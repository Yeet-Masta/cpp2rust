extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn _mm_load_pd_0(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_0 = { (result.as_pointer()).to_any() };
        (__tmp_0).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_0).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_loadu_pd_1(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_1 = { (result.as_pointer()).to_any() };
        (__tmp_1).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_1).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_load1_pd_2(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_pd((p.read()) as _)));
}
pub fn _mm_loadr_pd_3(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_pd(
        (elem!(p, 0).read()) as _,
        (elem!(p, 1).read()) as _
    )));
}
pub fn _mm_load_sd_4(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_sd((p.read()) as _)));
}
pub fn _mm_loadh_pd_5(
    a: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<f64>,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let a: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(a));
    (*a.borrow_mut()).lanes[(1) as usize] = (p.read());
    return (*a.borrow()).clone();
}
pub fn _mm_loadl_pd_6(
    a: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<f64>,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let a: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(a));
    (*a.borrow_mut()).lanes[(0) as usize] = (p.read());
    return (*a.borrow()).clone();
}
pub fn _mm_store_sd_7(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    p.write({ (*value.borrow()).lanes[(0) as usize] });
}
pub fn _mm_storel_pd_8(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    p.write({ (*value.borrow()).lanes[(0) as usize] });
}
pub fn _mm_storeh_pd_9(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    p.write({ (*value.borrow()).lanes[(1) as usize] });
}
pub fn _mm_store_pd_10(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_2 = { (p).to_any() };
        (__tmp_2).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_2).clone())
    };
}
pub fn _mm_storeu_pd_11(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_3 = { (p).to_any() };
        (__tmp_3).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_3).clone())
    };
}
pub fn _mm_store1_pd_12(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let __rhs = {
        elem!(p, 1).write({ (*value.borrow()).lanes[(0) as usize] });
        (elem!(p, 1).read())
    };
    elem!(p, 0).write(__rhs);
}
pub fn _mm_store_pd1_13(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let __rhs = {
        elem!(p, 1).write({ (*value.borrow()).lanes[(0) as usize] });
        (elem!(p, 1).read())
    };
    elem!(p, 0).write(__rhs);
}
pub fn _mm_storer_pd_14(mut p: Ptr<f64>, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    elem!(p, 0).write({ (*value.borrow()).lanes[(1) as usize] });
    elem!(p, 1).write({ (*value.borrow()).lanes[(0) as usize] });
}
pub fn _mm_load_si128_15(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_4 = { (result.as_pointer()).to_any() };
        (__tmp_4).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_4).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_loadu_si128_16(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_5 = { (result.as_pointer()).to_any() };
        (__tmp_5).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_5).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_loadu_si64_17(mut p: AnyPtr) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let value: Value<i64> = Rc::new(RefCell::new(0_i64));
    {
        let mut __tmp_6 = { (value.as_pointer()).to_any() };
        (__tmp_6).memcpy(&(p), (::std::mem::size_of::<i64>()));
        ((__tmp_6).clone())
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        (((*value.borrow()) as u64) as i64) as _
    )));
}
pub fn _mm_storeu_si64_18(mut p: AnyPtr, value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(&((value.as_pointer()).to_any()), (8_usize));
        ((p).clone())
    };
}
pub fn _mm_loadu_si32_19(mut p: AnyPtr) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
    {
        let mut __tmp_7 = { (value.as_pointer()).to_any() };
        (__tmp_7).memcpy(&(p), (::std::mem::size_of::<i32>()));
        ((__tmp_7).clone())
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        (((*value.borrow()) as u32) as i64) as _
    )));
}
pub fn _mm_storeu_si32_20(mut p: AnyPtr, value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(&((value.as_pointer()).to_any()), (4_usize));
        ((p).clone())
    };
}
pub fn _mm_loadu_si16_21(mut p: AnyPtr) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let value: Value<i16> = Rc::new(RefCell::new(0_i16));
    {
        let mut __tmp_8 = { (value.as_pointer()).to_any() };
        (__tmp_8).memcpy(&(p), (::std::mem::size_of::<i16>()));
        ((__tmp_8).clone())
    };
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(
        0,
        (((*value.borrow()) as u16) as i64) as _
    )));
}
pub fn _mm_storeu_si16_22(mut p: AnyPtr, value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(&((value.as_pointer()).to_any()), (2_usize));
        ((p).clone())
    };
}
pub fn _mm_loadl_epi64_23(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    return ({ _mm_loadu_si64_17((p).to_any()) });
}
pub fn _mm_storel_epi64_24(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_9 = { (p).to_any() };
        (__tmp_9).memcpy(&((value.as_pointer()).to_any()), (8_usize));
        ((__tmp_9).clone())
    };
}
pub fn _mm_store_si128_25(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_10 = { (p).to_any() };
        (__tmp_10).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_10).clone())
    };
}
pub fn _mm_storeu_si128_26(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_11 = { (p).to_any() };
        (__tmp_11).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_11).clone())
    };
}
pub fn _mm_stream_pd_27(mut p: AnyPtr, value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>()),
        );
        ((p).clone())
    };
}
pub fn _mm_stream_si128_28(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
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
pub fn _mm_stream_si32_29(mut p: AnyPtr, value: i32) {
    let value: Value<i32> = Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<i32>()),
        );
        ((p).clone())
    };
}
pub fn _mm_stream_si64_30(mut p: AnyPtr, value: i64) {
    let value: Value<i64> = Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<i64>()),
        );
        ((p).clone())
    };
}
pub fn _mm_maskmoveu_si128_31(
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i8>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let bytes: Value<::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>,
        >((*value.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i8; 16], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 16) {
            'for_body: {
                if (((*used.borrow()).lanes[(i) as usize] as i32) < 0) {
                    elem!(p, i).write({ (*bytes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_load_ps_32(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_12 = { (result.as_pointer()).to_any() };
        (__tmp_12).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((__tmp_12).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_loadu_ps_33(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_13 = { (result.as_pointer()).to_any() };
        (__tmp_13).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((__tmp_13).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_load_ss_34(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ss((p.read()) as _)));
}
pub fn _mm_load1_ps_35(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((p.read()) as _)));
}
pub fn _mm_loadr_ps_36(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_ps(
        (elem!(p, 0).read()) as _,
        (elem!(p, 1).read()) as _,
        (elem!(p, 2).read()) as _,
        (elem!(p, 3).read()) as _
    )));
}
pub fn _mm_store_ss_37(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    p.write({ (*value.borrow()).lanes[(0) as usize] });
}
pub fn _mm_store_ps_38(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_14 = { (p).to_any() };
        (__tmp_14).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((__tmp_14).clone())
    };
}
pub fn _mm_storeu_ps_39(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_15 = { (p).to_any() };
        (__tmp_15).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((__tmp_15).clone())
    };
}
pub fn _mm_stream_ps_40(mut p: AnyPtr, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>()),
        );
        ((p).clone())
    };
}
pub fn _mm_store1_ps_41(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let __rhs = {
        let __rhs = {
            let __rhs = {
                elem!(p, 3).write({ (*value.borrow()).lanes[(0) as usize] });
                (elem!(p, 3).read())
            };
            elem!(p, 2).write(__rhs);
            (elem!(p, 2).read())
        };
        elem!(p, 1).write(__rhs);
        (elem!(p, 1).read())
    };
    elem!(p, 0).write(__rhs);
}
pub fn _mm_store_ps1_42(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let __rhs = {
        let __rhs = {
            let __rhs = {
                elem!(p, 3).write({ (*value.borrow()).lanes[(0) as usize] });
                (elem!(p, 3).read())
            };
            elem!(p, 2).write(__rhs);
            (elem!(p, 2).read())
        };
        elem!(p, 1).write(__rhs);
        (elem!(p, 1).read())
    };
    elem!(p, 0).write(__rhs);
}
pub fn _mm_storer_ps_43(mut p: Ptr<f32>, value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>) {
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                elem!(p, i).write({ (*value.borrow()).lanes[(3 - i) as usize] });
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_lddqu_si128_44(
    mut p: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        <Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>>::default();
    {
        let mut __tmp_16 = { (result.as_pointer()).to_any() };
        (__tmp_16).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>()),
        );
        ((__tmp_16).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm_stream_load_si128_45(
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    return ({
        _mm_load_si128_15(p.reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>())
    });
}
pub fn _mm_broadcast_ss_46(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set1_ps((p.read()) as _)));
}
pub fn _mm256_broadcast_ss_47(
    mut p: Ptr<f32>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_ps((p.read()) as _)));
}
pub fn _mm256_broadcast_sd_48(
    mut p: Ptr<f64>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set1_pd((p.read()) as _)));
}
pub fn _mm256_broadcast_pd_49(
    mut p: Ptr<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128d(
        (p.read()).into(),
        (p.read()).into()
    )));
}
pub fn _mm256_broadcast_ps_50(
    mut p: Ptr<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128(
        (p.read()).into(),
        (p.read()).into()
    )));
}
pub fn _mm256_load_pd_51(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_17 = { (result.as_pointer()).to_any() };
        (__tmp_17).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_17).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_store_pd_52(
    mut p: Ptr<f64>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_18 = { (p).to_any() };
        (__tmp_18).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_18).clone())
    };
}
pub fn _mm256_loadu_pd_53(mut p: Ptr<f64>) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_19 = { (result.as_pointer()).to_any() };
        (__tmp_19).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_19).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_storeu_pd_54(
    mut p: Ptr<f64>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_20 = { (p).to_any() };
        (__tmp_20).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_20).clone())
    };
}
pub fn _mm256_stream_pd_55(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>()),
        );
        ((p).clone())
    };
}
pub fn _mm256_load_ps_56(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_21 = { (result.as_pointer()).to_any() };
        (__tmp_21).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((__tmp_21).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_store_ps_57(
    mut p: Ptr<f32>,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_22 = { (p).to_any() };
        (__tmp_22).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((__tmp_22).clone())
    };
}
pub fn _mm256_loadu_ps_58(mut p: Ptr<f32>) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_23 = { (result.as_pointer()).to_any() };
        (__tmp_23).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((__tmp_23).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_storeu_ps_59(
    mut p: Ptr<f32>,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_24 = { (p).to_any() };
        (__tmp_24).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((__tmp_24).clone())
    };
}
pub fn _mm256_stream_ps_60(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>()),
        );
        ((p).clone())
    };
}
pub fn _mm256_load_si256_61(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_25 = { (result.as_pointer()).to_any() };
        (__tmp_25).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_25).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_loadu_si256_62(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_26 = { (result.as_pointer()).to_any() };
        (__tmp_26).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_26).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_lddqu_si256_63(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        <Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>>::default();
    {
        let mut __tmp_27 = { (result.as_pointer()).to_any() };
        (__tmp_27).memcpy(
            &((p).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_27).clone())
    };
    return (*result.borrow()).clone();
}
pub fn _mm256_store_si256_64(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_28 = { (p).to_any() };
        (__tmp_28).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_28).clone())
    };
}
pub fn _mm256_storeu_si256_65(
    mut p: Ptr<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        let mut __tmp_29 = { (p).to_any() };
        (__tmp_29).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((__tmp_29).clone())
    };
}
pub fn _mm256_stream_si256_66(
    mut p: AnyPtr,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    {
        (p).memcpy(
            &((value.as_pointer()).to_any()),
            (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>()),
        );
        ((p).clone())
    };
}
pub fn _mm_maskload_ps_67(
    mut p: Ptr<f32>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_maskstore_ps_68(
    mut p: Ptr<f32>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    value: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_maskload_pd_69(
    mut p: Ptr<f64>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_f64])));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_maskstore_pd_70(
    mut p: Ptr<f64>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    value: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm256_maskload_ps_71(
    mut p: Ptr<f32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0_f32])));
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
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_maskstore_ps_72(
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
pub fn _mm256_maskload_pd_73(
    mut p: Ptr<f64>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_f64])));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_maskstore_pd_74(
    mut p: Ptr<f64>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm256_loadu2_m128_75(
    mut high: Ptr<f32>,
    mut low: Ptr<f32>,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128(
        ({ _mm_loadu_ps_33(high,) }).into(),
        ({ _mm_loadu_ps_33(low,) }).into()
    )));
}
pub fn _mm256_storeu2_m128_76(
    mut high: Ptr<f32>,
    mut low: Ptr<f32>,
    value: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    ({
        _mm_storeu_ps_39((low).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castps256_ps128(
                ((*value.borrow()).clone()).into()
            )))
        })
    });
    ({
        _mm_storeu_ps_39((high).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_ps(
                ((*value.borrow()).clone()).into(),
                1
            )))
        })
    });
}
pub fn _mm256_loadu2_m128d_77(
    mut high: Ptr<f64>,
    mut low: Ptr<f64>,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128d(
        ({ _mm_loadu_pd_1(high,) }).into(),
        ({ _mm_loadu_pd_1(low,) }).into()
    )));
}
pub fn _mm256_storeu2_m128d_78(
    mut high: Ptr<f64>,
    mut low: Ptr<f64>,
    value: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    ({
        _mm_storeu_pd_11((low).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castpd256_pd128(
                ((*value.borrow()).clone()).into()
            )))
        })
    });
    ({
        _mm_storeu_pd_11((high).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_pd(
                ((*value.borrow()).clone()).into(),
                1
            )))
        })
    });
}
pub fn _mm256_loadu2_m128i_79(
    mut high: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    mut low: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    return ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_set_m128i(
        ({ _mm_loadu_si128_16(high,) }).into(),
        ({ _mm_loadu_si128_16(low,) }).into()
    )));
}
pub fn _mm256_storeu2_m128i_80(
    mut high: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    mut low: Ptr<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    ({
        _mm_storeu_si128_26((low).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_castsi256_si128(
                ((*value.borrow()).clone()).into()
            )))
        })
    });
    ({
        _mm_storeu_si128_26((high).clone(), {
            ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_extractf128_si256(
                ((*value.borrow()).clone()).into(),
                1
            )))
        })
    });
}
pub fn _mm256_stream_load_si256_81(
    mut p: AnyPtr,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    return ({
        _mm256_load_si256_61(
            p.reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
        )
    });
}
pub fn _mm_maskload_epi32_82(
    mut p: Ptr<i32>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0])));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mm_maskstore_epi32_83(
    mut p: Ptr<i32>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*value.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_maskload_epi64_84(
    mut p: Ptr<i64>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_i64])));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_maskstore_epi64_85(
    mut p: Ptr<i64>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    value: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm256_maskload_epi32_86(
    mut p: Ptr<i32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0])));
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
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((*result.borrow()).clone());
}
pub fn _mm256_maskstore_epi32_87(
    mut p: Ptr<i32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*value.borrow()).clone())));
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
pub fn _mm256_maskload_epi64_88(
    mut p: Ptr<i64>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_i64])));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    (*result.borrow_mut()).lanes[(i) as usize] = (elem!(p, i).read());
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_maskstore_epi64_89(
    mut p: Ptr<i64>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    value: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
) {
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let value: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(value));
    let lanes: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*value.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    elem!(p, i).write({ (*lanes.borrow()).lanes[(i) as usize] });
                }
            }
            i.prefix_inc();
        }
    }
}
pub fn _mm_mask_i32gather_epi32_90(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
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
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                    {
                        let mut __tmp_30 = { (value.as_pointer()).to_any() };
                        (__tmp_30).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_30).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mm_i32gather_epi32_91(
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
                    let mut __tmp_31 = { (value.as_pointer()).to_any() };
                    (__tmp_31).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i32>()),
                    );
                    ((__tmp_31).clone())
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
pub fn _mm_mask_i32gather_epi64_92(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_i64])));
    let others: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                    {
                        let mut __tmp_32 = { (value.as_pointer()).to_any() };
                        (__tmp_32).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i64>()),
                        );
                        ((__tmp_32).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i32gather_epi64_93(
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_i64])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                {
                    let mut __tmp_33 = { (value.as_pointer()).to_any() };
                    (__tmp_33).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_33).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_i32gather_ps_94(
    other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let others: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                    {
                        let mut __tmp_34 = { (value.as_pointer()).to_any() };
                        (__tmp_34).memcpy(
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
                        ((__tmp_34).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i32gather_ps_95(
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                {
                    let mut __tmp_35 = { (value.as_pointer()).to_any() };
                    (__tmp_35).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f32>()),
                    );
                    ((__tmp_35).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_i32gather_pd_96(
    other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_f64])));
    let others: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_36 = { (value.as_pointer()).to_any() };
                        (__tmp_36).memcpy(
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
                        ((__tmp_36).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i32gather_pd_97(
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_f64])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                {
                    let mut __tmp_37 = { (value.as_pointer()).to_any() };
                    (__tmp_37).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f64>()),
                    );
                    ((__tmp_37).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_i64gather_epi32_98(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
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
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                    {
                        let mut __tmp_38 = { (value.as_pointer()).to_any() };
                        (__tmp_38).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_38).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mm_i64gather_epi32_99(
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
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                {
                    let mut __tmp_39 = { (value.as_pointer()).to_any() };
                    (__tmp_39).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i32>()),
                    );
                    ((__tmp_39).clone())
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
pub fn _mm_mask_i64gather_epi64_100(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_i64])));
    let others: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                    {
                        let mut __tmp_40 = { (value.as_pointer()).to_any() };
                        (__tmp_40).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i64>()),
                        );
                        ((__tmp_40).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i64gather_epi64_101(
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_i64])));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                {
                    let mut __tmp_41 = { (value.as_pointer()).to_any() };
                    (__tmp_41).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_41).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_i64gather_ps_102(
    other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let others: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                    {
                        let mut __tmp_42 = { (value.as_pointer()).to_any() };
                        (__tmp_42).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f32>()),
                        );
                        ((__tmp_42).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i64gather_ps_103(
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                {
                    let mut __tmp_43 = { (value.as_pointer()).to_any() };
                    (__tmp_43).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f32>()),
                    );
                    ((__tmp_43).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_mask_i64gather_pd_104(
    other: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_f64])));
    let others: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_44 = { (value.as_pointer()).to_any() };
                        (__tmp_44).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_44).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm_i64gather_pd_105(
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 2],
            ::libcc2rs::Align16,
        >>::from_first([0_f64])));
    let indices: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                {
                    let mut __tmp_45 = { (value.as_pointer()).to_any() };
                    (__tmp_45).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f64>()),
                    );
                    ((__tmp_45).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i32gather_epi32_106(
    other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0])));
    let others: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*other.borrow()).clone())));
    let indices: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                    {
                        let mut __tmp_46 = { (value.as_pointer()).to_any() };
                        (__tmp_46).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_46).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((*result.borrow()).clone());
}
pub fn _mm256_i32gather_epi32_107(
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0])));
    let indices: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                {
                    let mut __tmp_47 = { (value.as_pointer()).to_any() };
                    (__tmp_47).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i32>()),
                    );
                    ((__tmp_47).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    >((*result.borrow()).clone());
}
pub fn _mm256_mask_i32gather_epi64_108(
    other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_i64])));
    let others: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                    {
                        let mut __tmp_48 = { (value.as_pointer()).to_any() };
                        (__tmp_48).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    (((*indices.borrow()).lanes[(i) as usize] as i64)
                                        * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i64>()),
                        );
                        ((__tmp_48).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i32gather_epi64_109(
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_i64])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                {
                    let mut __tmp_49 = { (value.as_pointer()).to_any() };
                    (__tmp_49).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_49).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i32gather_ps_110(
    other: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0_f32])));
    let others: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                    {
                        let mut __tmp_50 = { (value.as_pointer()).to_any() };
                        (__tmp_50).memcpy(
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
                        ((__tmp_50).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i32gather_ps_111(
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 8],
            ::libcc2rs::Align32,
        >>::from_first([0_f32])));
    let indices: Value<::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i32; 8], ::libcc2rs::Align32>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 8) {
            'for_body: {
                let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                {
                    let mut __tmp_51 = { (value.as_pointer()).to_any() };
                    (__tmp_51).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f32>()),
                    );
                    ((__tmp_51).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i32gather_pd_112(
    other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_f64])));
    let others: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_52 = { (value.as_pointer()).to_any() };
                        (__tmp_52).memcpy(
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
                        ((__tmp_52).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i32gather_pd_113(
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_f64])));
    let indices: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*index.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                {
                    let mut __tmp_53 = { (value.as_pointer()).to_any() };
                    (__tmp_53).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                (((*indices.borrow()).lanes[(i) as usize] as i64) * (scale as i64))
                                    as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f64>()),
                    );
                    ((__tmp_53).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i64gather_epi32_114(
    other: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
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
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                    {
                        let mut __tmp_54 = { (value.as_pointer()).to_any() };
                        (__tmp_54).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i32>()),
                        );
                        ((__tmp_54).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return ::libcc2rs::bit_cast::<
        ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>,
    >((*result.borrow()).clone());
}
pub fn _mm256_i64gather_epi32_115(
    mut p: Ptr<i32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0])));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<i32> = Rc::new(RefCell::new(0_i32));
                {
                    let mut __tmp_55 = { (value.as_pointer()).to_any() };
                    (__tmp_55).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i32>()),
                    );
                    ((__tmp_55).clone())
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
pub fn _mm256_mask_i64gather_epi64_116(
    other: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_i64])));
    let others: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*mask.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                    {
                        let mut __tmp_56 = { (value.as_pointer()).to_any() };
                        (__tmp_56).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<i64>()),
                        );
                        ((__tmp_56).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i64gather_epi64_117(
    mut p: Ptr<i64>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [i64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_i64])));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<i64> = Rc::new(RefCell::new(0_i64));
                {
                    let mut __tmp_57 = { (value.as_pointer()).to_any() };
                    (__tmp_57).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<i64>()),
                    );
                    ((__tmp_57).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i64gather_ps_118(
    other: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let other: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let others: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>,
            ::libcc2rs::Vector<[i32; 4], ::libcc2rs::Align16>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0) {
                    let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                    {
                        let mut __tmp_58 = { (value.as_pointer()).to_any() };
                        (__tmp_58).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f32>()),
                        );
                        ((__tmp_58).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i64gather_ps_119(
    mut p: Ptr<f32>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f32; 4],
            ::libcc2rs::Align16,
        >>::from_first([0_f32])));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<f32> = Rc::new(RefCell::new(0_f32));
                {
                    let mut __tmp_59 = { (value.as_pointer()).to_any() };
                    (__tmp_59).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f32>()),
                    );
                    ((__tmp_59).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_mask_i64gather_pd_120(
    other: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mask: ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let other: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(other));
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let mask: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(mask));
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_f64])));
    let others: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*other.borrow()).clone()));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    let used: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(::libcc2rs::bit_cast::<
            ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>,
            ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
        >((*mask.borrow()).clone())));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                (*result.borrow_mut()).lanes[(i) as usize] =
                    { (*others.borrow()).lanes[(i) as usize] };
                if ((*used.borrow()).lanes[(i) as usize] < 0_i64) {
                    let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                    {
                        let mut __tmp_60 = { (value.as_pointer()).to_any() };
                        (__tmp_60).memcpy(
                            &({
                                (p.reinterpret_cast::<i8>().offset(
                                    ((*indices.borrow()).lanes[(i) as usize] * (scale as i64))
                                        as isize,
                                ))
                                .to_any()
                            }),
                            (::std::mem::size_of::<f64>()),
                        );
                        ((__tmp_60).clone())
                    };
                    (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
                }
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mm256_i64gather_pd_121(
    mut p: Ptr<f64>,
    index: ::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>,
    mut scale: i32,
) -> ::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32> {
    let index: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(index));
    let result: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new(<::libcc2rs::Vector<
            [f64; 4],
            ::libcc2rs::Align32,
        >>::from_first([0_f64])));
    let indices: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> =
        Rc::new(RefCell::new((*index.borrow()).clone()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                let value: Value<f64> = Rc::new(RefCell::new(0_f64));
                {
                    let mut __tmp_61 = { (value.as_pointer()).to_any() };
                    (__tmp_61).memcpy(
                        &({
                            (p.reinterpret_cast::<i8>().offset(
                                ((*indices.borrow()).lanes[(i) as usize] * (scale as i64)) as isize,
                            ))
                            .to_any()
                        }),
                        (::std::mem::size_of::<f64>()),
                    );
                    ((__tmp_61).clone())
                };
                (*result.borrow_mut()).lanes[(i) as usize] = { (*value.borrow()) };
            }
            i.prefix_inc();
        }
    }
    return (*result.borrow()).clone();
}
pub fn _mulx_u32_122(mut a: u32, mut b: u32, mut high: Ptr<u32>) -> u32 {
    let mut product: u64 = (a as u64).wrapping_mul((b as u64));
    high.write(((product >> 32) as u32));
    return (product as u32);
}
pub fn _mulx_u64_123(mut a: u64, mut b: u64, mut high: Ptr<u64>) -> u64 {
    let mut product: u128 = (a as u128).wrapping_mul((b as u128));
    high.write(((product >> 64) as u64));
    return (product as u64);
}
pub fn _addcarry_u32_124(mut carry: u8, mut a: u32, mut b: u32, mut result: Ptr<u32>) -> u8 {
    let mut sum: u64 =
        ((a as u64).wrapping_add((b as u64))).wrapping_add(((((carry as i32) != 0) as i32) as u64));
    result.write((sum as u32));
    return ((sum >> 32) as u8);
}
pub fn _subborrow_u32_125(mut borrow: u8, mut a: u32, mut b: u32, mut result: Ptr<u32>) -> u8 {
    let mut difference: u64 = ((a as u64).wrapping_sub((b as u64)))
        .wrapping_sub(((((borrow as i32) != 0) as i32) as u64));
    result.write((difference as u32));
    return ((((difference >> 32) != 0_u64) as i32) as u8);
}
pub fn _addcarry_u64_126(mut carry: u8, mut a: u64, mut b: u64, mut result: Ptr<u64>) -> u8 {
    let mut sum: u128 = ((a as u128).wrapping_add((b as u128)))
        .wrapping_add(((((carry as i32) != 0) as i32) as u128));
    result.write((sum as u64));
    return ((sum >> 64) as u8);
}
pub fn _subborrow_u64_127(mut borrow: u8, mut a: u64, mut b: u64, mut result: Ptr<u64>) -> u8 {
    let mut difference: u128 = ((a as u128).wrapping_sub((b as u128)))
        .wrapping_sub(((((borrow as i32) != 0) as i32) as u128));
    result.write((difference as u64));
    return ((((difference >> 64) != 0_u128) as i32) as u8);
}
pub fn _addcarryx_u32_128(mut carry: u8, mut a: u32, mut b: u32, mut result: Ptr<u32>) -> u8 {
    return ({ _addcarry_u32_124(carry, a, b, result) });
}
pub fn _addcarryx_u64_129(mut carry: u8, mut a: u64, mut b: u64, mut result: Ptr<u64>) -> u8 {
    return ({ _addcarry_u64_126(carry, a, b, result) });
}
pub fn _loadbe_i16_130(mut p: AnyPtr) -> i16 {
    let value: Value<u16> = Rc::new(RefCell::new(0_u16));
    {
        let mut __tmp_62 = { (value.as_pointer()).to_any() };
        (__tmp_62).memcpy(&(p), (::std::mem::size_of::<u16>()));
        ((__tmp_62).clone())
    };
    return ((({ (*value.borrow()) }).swap_bytes()) as i16);
}
pub fn _storebe_i16_131(mut p: AnyPtr, mut value: i16) {
    let swapped: Value<u16> = Rc::new(RefCell::new((value as u16).swap_bytes()));
    {
        (p).memcpy(
            &((swapped.as_pointer()).to_any()),
            (::std::mem::size_of::<u16>()),
        );
        ((p).clone())
    };
}
pub fn _loadbe_i32_132(mut p: AnyPtr) -> i32 {
    let value: Value<u32> = Rc::new(RefCell::new(0_u32));
    {
        let mut __tmp_63 = { (value.as_pointer()).to_any() };
        (__tmp_63).memcpy(&(p), (::std::mem::size_of::<u32>()));
        ((__tmp_63).clone())
    };
    return ((({ (*value.borrow()) }).swap_bytes()) as i32);
}
pub fn _storebe_i32_133(mut p: AnyPtr, mut value: i32) {
    let swapped: Value<u32> = Rc::new(RefCell::new((value as u32).swap_bytes()));
    {
        (p).memcpy(
            &((swapped.as_pointer()).to_any()),
            (::std::mem::size_of::<u32>()),
        );
        ((p).clone())
    };
}
pub fn _loadbe_i64_134(mut p: AnyPtr) -> i64 {
    let value: Value<u64> = Rc::new(RefCell::new(0_u64));
    {
        let mut __tmp_64 = { (value.as_pointer()).to_any() };
        (__tmp_64).memcpy(&(p), (::std::mem::size_of::<u64>()));
        ((__tmp_64).clone())
    };
    return ((({ (*value.borrow()) }).swap_bytes()) as i64);
}
pub fn _storebe_i64_135(mut p: AnyPtr, mut value: i64) {
    let swapped: Value<u64> = Rc::new(RefCell::new((value as u64).swap_bytes()));
    {
        (p).memcpy(
            &((swapped.as_pointer()).to_any()),
            (::std::mem::size_of::<u64>()),
        );
        ((p).clone())
    };
}
pub fn show_136(mut name: Ptr<i8>, mut p: AnyPtr, mut n: i32) {
    let b: Value<Box<[u8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_65 = { (b.decay()).to_any() };
        (__tmp_65).memcpy(&(p), (n as usize));
        ((__tmp_65).clone())
    };
    printf!(b"%s ", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while (i < n) {
            'for_body: {
                printf!(b"%02x", ((*b.borrow())[(i) as usize] as i32));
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
}
thread_local!(
    pub static v128i_137: Value<Box<[::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>::default())
                .collect::<Box<[::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>]>>(),
        ));
);
thread_local!(
    pub static v128_138: Value<Box<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>::default())
                .collect::<Box<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>]>>(),
        ));
);
thread_local!(
    pub static v128d_139: Value<Box<[::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>::default())
                .collect::<Box<[::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>]>>(),
        ));
);
thread_local!(
    pub static v256i_140: Value<Box<[::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>::default())
                .collect::<Box<[::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>]>>(),
        ));
);
thread_local!(
    pub static v256_141: Value<Box<[::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>::default())
                .collect::<Box<[::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>]>>(),
        ));
);
thread_local!(
    pub static v256d_142: Value<Box<[::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>]>> =
        Rc::new(RefCell::new(
            (0..3)
                .map(|_| <::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>::default())
                .collect::<Box<[::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>]>>(),
        ));
);
thread_local!(
    pub static mem_143: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_u8).collect::<Box<[u8]>>()));
);
thread_local!(
    pub static mem2_144: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_u8).collect::<Box<[u8]>>()));
);
pub fn reset_145() {
    {
        let mut i: i32 = 0;
        'loop_: while (i < 128) {
            'for_body: {
                {
                    (*mem_143.with(Value::clone).borrow_mut())[(i) as usize] =
                        (((i * 7) + 1) as u8);
                    (*mem2_144.with(Value::clone).borrow_mut())[(i) as usize] = 17_u8
                };
            }
            i.prefix_inc();
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let bytes: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..96).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let f: Value<Box<[f32]>> =
        Rc::new(RefCell::new((0..24).map(|_| 0_f32).collect::<Box<[f32]>>()));
    let d: Value<Box<[f64]>> =
        Rc::new(RefCell::new((0..12).map(|_| 0_f64).collect::<Box<[f64]>>()));
    {
        let mut i: i32 = 0;
        'loop_: while (i < 96) {
            'for_body: {
                (*bytes.borrow_mut())[(i) as usize] = (((i * 37) + (i >> 3)) as i8);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 24) {
            'for_body: {
                (*f.borrow_mut())[(i) as usize] = (((i - 9) as f32) * 1.75_f32);
            }
            i.prefix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 12) {
            'for_body: {
                (*d.borrow_mut())[(i) as usize] = (((i - 4) as f64) * 2.25_f64);
            }
            i.prefix_inc();
        }
    }
    {
        ((v128i_137.with(|v| v.decay())).to_any()).memcpy(
            &((bytes.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>; 3]>()),
        );
        ((v128i_137.with(|v| v.decay())).to_any())
    };
    {
        ((v256i_140.with(|v| v.decay())).to_any()).memcpy(
            &((bytes.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>; 3]>()),
        );
        ((v256i_140.with(|v| v.decay())).to_any())
    };
    {
        ((v128_138.with(|v| v.decay())).to_any()).memcpy(
            &((f.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>; 3]>()),
        );
        ((v128_138.with(|v| v.decay())).to_any())
    };
    {
        ((v256_141.with(|v| v.decay())).to_any()).memcpy(
            &((f.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>; 3]>()),
        );
        ((v256_141.with(|v| v.decay())).to_any())
    };
    {
        ((v128d_139.with(|v| v.decay())).to_any()).memcpy(
            &((d.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>; 3]>()),
        );
        ((v128d_139.with(|v| v.decay())).to_any())
    };
    {
        ((v256d_142.with(|v| v.decay())).to_any()).memcpy(
            &((d.decay()).to_any()),
            (::std::mem::size_of::<[::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>; 3]>()),
        );
        ((v256d_142.with(|v| v.decay())).to_any())
    };
    let i4: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_setr_epi32(3, 0, 5, 2))),
    ));
    let l2: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm_set_epi64x(1, 4))),
    ));
    let i8: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi32(3, 0, 5, 2, 7, 1, 6, 4))),
    ));
    let l4: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
        ::libcc2rs::Vector::from(::libcc2rs::simd!(_mm256_setr_epi64x(3, 0, 5, 2))),
    ));
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _addcarry_u32_124(
                    250_u8,
                    5_u32,
                    250_u32,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_addcarry_u32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _subborrow_u32_125(
                    250_u8,
                    5_u32,
                    250_u32,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_subborrow_u32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _addcarry_u64_126(
                    250_u8,
                    5_u64,
                    250_u64,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_addcarry_u64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _subborrow_u64_127(
                    250_u8,
                    5_u64,
                    250_u64,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_subborrow_u64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _addcarryx_u32_128(
                    250_u8,
                    5_u32,
                    250_u32,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_addcarryx_u32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u8> = Rc::new(RefCell::new(
            ({
                _addcarryx_u64_129(
                    250_u8,
                    5_u64,
                    250_u64,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_addcarryx_u64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u8>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_stream_load_si256_81(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).to_any(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_stream_load_si256"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_maskload_epi32_82(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_maskload_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_maskstore_epi32_83(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_maskstore_epi32"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_maskload_epi64_84(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_maskload_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_maskstore_epi64_85(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_maskstore_epi64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_maskload_epi32_86(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_maskload_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_maskstore_epi32_87(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v256i_140.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_maskstore_epi32"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_maskload_epi64_88(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_maskload_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_maskstore_epi64_89(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v256i_140.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_maskstore_epi64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i32gather_epi32_90(
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*i4.borrow()).clone() },
                    { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i32gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i32gather_epi32_91(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*i4.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i32gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i32gather_epi64_92(
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*i4.borrow()).clone() },
                    { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i32gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i32gather_epi64_93(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*i4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i32gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i32gather_ps_94(
                    { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*i4.borrow()).clone() },
                    { ((*v128_138.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i32gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i32gather_ps_95(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*i4.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i32gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i32gather_pd_96(
                    { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*i4.borrow()).clone() },
                    { ((*v128d_139.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i32gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i32gather_pd_97(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*i4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i32gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i64gather_epi32_98(
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*l2.borrow()).clone() },
                    { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i64gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i64gather_epi32_99(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*l2.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i64gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i64gather_epi64_100(
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*l2.borrow()).clone() },
                    { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i64gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i64gather_epi64_101(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*l2.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i64gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i64gather_ps_102(
                    { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*l2.borrow()).clone() },
                    { ((*v128_138.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i64gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i64gather_ps_103(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*l2.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i64gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_mask_i64gather_pd_104(
                    { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*l2.borrow()).clone() },
                    { ((*v128d_139.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_mask_i64gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_i64gather_pd_105(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*l2.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_i64gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i32gather_epi32_106(
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*i8.borrow()).clone() },
                    { ((*v256i_140.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i32gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i32gather_epi32_107(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*i8.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i32gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i32gather_epi64_108(
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*i4.borrow()).clone() },
                    { ((*v256i_140.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i32gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i32gather_epi64_109(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*i4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i32gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i32gather_ps_110(
                    { ((*v256_141.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*i8.borrow()).clone() },
                    { ((*v256_141.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i32gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i32gather_ps_111(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*i8.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i32gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i32gather_pd_112(
                    { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*i4.borrow()).clone() },
                    { ((*v256d_142.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i32gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i32gather_pd_113(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*i4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i32gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i64gather_epi32_114(
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*l4.borrow()).clone() },
                    { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i64gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm256_i64gather_epi32_115(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i32>(),
                    { (*l4.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i64gather_epi32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i64gather_epi64_116(
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*l4.borrow()).clone() },
                    { ((*v256i_140.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i64gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i64gather_epi64_117(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i64>(),
                    { (*l4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i64gather_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i64gather_ps_118(
                    { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*l4.borrow()).clone() },
                    { ((*v128_138.with(Value::clone).borrow())[(1) as usize]).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i64gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm256_i64gather_ps_119(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { (*l4.borrow()).clone() },
                    4,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i64gather_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_mask_i64gather_pd_120(
                    { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*l4.borrow()).clone() },
                    { ((*v256d_142.with(Value::clone).borrow())[(1) as usize]).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_mask_i64gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_i64gather_pd_121(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { (*l4.borrow()).clone() },
                    8,
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_i64gather_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_broadcast_ss_46(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_broadcast_ss"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_broadcast_ss_47(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_broadcast_ss"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_broadcast_sd_48(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_broadcast_sd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_broadcast_pd_49(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_broadcast_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_broadcast_ps_50(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_broadcast_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_load_pd_51(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_load_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_store_pd_52(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_store_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu_pd_53(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_storeu_pd_54(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm256_stream_pd_55(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_stream_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_load_ps_56(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_load_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_store_ps_57(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v256_141.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_store_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu_ps_58(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_storeu_ps_59(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v256_141.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm256_stream_ps_60(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v256_141.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_stream_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_load_si256_61(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_load_si256"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu_si256_62(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu_si256"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_lddqu_si256_63(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_lddqu_si256"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_store_si256_64(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_store_si256"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm256_storeu_si256_65(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu_si256"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm256_stream_si256_66(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_stream_si256"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_maskload_ps_67(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_maskload_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_maskstore_ps_68(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v128_138.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_maskstore_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_maskload_pd_69(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_maskload_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_maskstore_pd_70(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v128d_139.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_maskstore_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_maskload_ps_71(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_maskload_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_maskstore_ps_72(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v256_141.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_maskstore_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_maskload_pd_73(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_maskload_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_maskstore_pd_74(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v256d_142.with(Value::clone).borrow())[(1) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_maskstore_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu2_m128_75(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                    (mem_143.with(|v| v.decay()).offset((32) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu2_m128"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 8], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_storeu2_m128_76(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            (mem2_144.with(|v| v.decay()).offset((32) as isize)).reinterpret_cast::<f32>(),
            { ((*v256_141.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu2_m128"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu2_m128d_77(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                    (mem_143.with(|v| v.decay()).offset((32) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu2_m128d"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_storeu2_m128d_78(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            (mem2_144.with(|v| v.decay()).offset((32) as isize)).reinterpret_cast::<f64>(),
            { ((*v256d_142.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu2_m128d"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>> = Rc::new(RefCell::new(
            ({
                _mm256_loadu2_m128i_79(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                    (mem_143.with(|v| v.decay()).offset((32) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm256_loadu2_m128i"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 4], ::libcc2rs::Align32>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm256_storeu2_m128i_80(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            (mem2_144.with(|v| v.decay()).offset((32) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { ((*v256i_140.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm256_storeu2_m128i"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<u32> = Rc::new(RefCell::new(
            ({
                _mulx_u32_122(
                    250_u32,
                    5_u32,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mulx_u32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u32>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<u64> = Rc::new(RefCell::new(
            ({
                _mulx_u64_123(
                    250_u64,
                    5_u64,
                    mem2_144.with(|v| v.decay()).reinterpret_cast::<u64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mulx_u64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<u64>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load_pd_0(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadu_pd_1(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load1_pd_2(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load1_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadr_pd_3(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadr_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load_sd_4(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load_sd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadh_pd_5(
                    { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadh_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadl_pd_6(
                    { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadl_pd"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_store_sd_7(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_sd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storel_pd_8(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storel_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storeh_pd_9(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeh_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store_pd_10(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storeu_pd_11(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store1_pd_12(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store1_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store_pd1_13(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_pd1"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storer_pd_14(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f64>(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storer_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load_si128_15(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load_si128"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadu_si128_16(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_si128"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({ _mm_loadu_si64_17((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_si64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_storeu_si64_18(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_si64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({ _mm_loadu_si32_19((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_si32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_storeu_si32_20(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_si32"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({ _mm_loadu_si16_21((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_si16"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_storeu_si16_22(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_si16"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadl_epi64_23(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadl_epi64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_storel_epi64_24(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storel_epi64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store_si128_25(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_si128"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storeu_si128_26(
            (mem2_144.with(|v| v.decay()).offset((0) as isize))
                .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_si128"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_stream_pd_27(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128d_139.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_stream_pd"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_stream_si128_28(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_stream_si128"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_stream_si32_29(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            250,
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_stream_si32"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_stream_si64_30(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            250_i64,
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_stream_si64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_maskmoveu_si128_31(
            { ((*v128i_137.with(Value::clone).borrow())[(0) as usize]).clone() },
            { ((*v128i_137.with(Value::clone).borrow())[(1) as usize]).clone() },
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<i8>(),
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_maskmoveu_si128"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<i16> = Rc::new(RefCell::new(
            ({ _loadbe_i16_130((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_loadbe_i16"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<i16>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _storebe_i16_131(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            250_i16,
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_storebe_i16"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<i32> = Rc::new(RefCell::new(
            ({ _loadbe_i32_132((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_loadbe_i32"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<i32>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _storebe_i32_133(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            250,
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_storebe_i32"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<i64> = Rc::new(RefCell::new(
            ({ _loadbe_i64_134((mem_143.with(|v| v.decay()).offset((0) as isize)).to_any()) }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_loadbe_i64"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<i64>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _storebe_i64_135(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            250_i64,
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_storebe_i64"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_lddqu_si128_44(
                    (mem_143.with(|v| v.decay()).offset((0) as isize))
                        .reinterpret_cast::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_lddqu_si128"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_stream_load_si128_45(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).to_any(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_stream_load_si128"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[i64; 2], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load_ps_32(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadu_ps_33(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadu_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load_ss_34(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load_ss"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_load1_ps_35(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_load1_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    {
        let r: Value<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>> = Rc::new(RefCell::new(
            ({
                _mm_loadr_ps_36(
                    (mem_143.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
                )
            }),
        ));
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"_mm_loadr_ps"),
                (r.as_pointer()).to_any(),
                (::std::mem::size_of::<::libcc2rs::Vector<[f32; 4], ::libcc2rs::Align16>>() as i32),
            )
        });
        ({
            show_136(
                Ptr::<i8>::from_string_literal(b"+"),
                (mem2_144.with(|v| v.decay())).to_any(),
                8,
            )
        });
    }
    ({ reset_145() });
    ({
        _mm_store_ss_37(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_ss"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store_ps_38(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storeu_ps_39(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storeu_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_stream_ps_40(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).to_any(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_stream_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store1_ps_41(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store1_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_store_ps1_42(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_store_ps1"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    ({ reset_145() });
    ({
        _mm_storer_ps_43(
            (mem2_144.with(|v| v.decay()).offset((0) as isize)).reinterpret_cast::<f32>(),
            { ((*v128_138.with(Value::clone).borrow())[(0) as usize]).clone() },
        )
    });
    ({
        show_136(
            Ptr::<i8>::from_string_literal(b"_mm_storer_ps"),
            (mem2_144.with(|v| v.decay())).to_any(),
            64,
        )
    });
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = v128i_137.with(|_| ());
    let _ = v128_138.with(|_| ());
    let _ = v128d_139.with(|_| ());
    let _ = v256i_140.with(|_| ());
    let _ = v256_141.with(|_| ());
    let _ = v256d_142.with(|_| ());
    let _ = mem_143.with(|_| ());
    let _ = mem2_144.with(|_| ());
}
