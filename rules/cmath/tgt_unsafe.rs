// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

fn f1(a0: i32) -> i32 {
    a0.abs()
}
fn f2(a0: i64) -> i64 {
    a0.abs()
}
fn f3(a0: i64) -> i64 {
    a0.abs()
}
fn f5(a0: i32) -> f64 {
    (a0 as f64).log2()
}
fn f6(a0: f64) -> f64 {
    a0.abs()
}
fn f7(a0: f32) -> f32 {
    a0.abs()
}
fn f8(a0: f32) -> f32 {
    a0.sqrt()
}
fn f9(a0: f32) -> f32 {
    a0.cbrt()
}
fn f10(a0: f32) -> f32 {
    a0.abs()
}
fn f11(a0: f32) -> f32 {
    a0.floor()
}
fn f12(a0: f32) -> f32 {
    a0.ceil()
}
fn f13(a0: f32) -> f32 {
    a0.trunc()
}
fn f14(a0: f32) -> f32 {
    a0.exp()
}
fn f15(a0: f32) -> f32 {
    a0.exp2()
}
fn f16(a0: f32) -> f32 {
    a0.exp_m1()
}
fn f17(a0: f32) -> f32 {
    a0.ln()
}
fn f18(a0: f32) -> f32 {
    a0.log10()
}
fn f19(a0: f32) -> f32 {
    a0.ln_1p()
}
fn f20(a0: f32) -> f32 {
    a0.tan()
}
fn f21(a0: f32) -> f32 {
    a0.asin()
}
fn f22(a0: f32) -> f32 {
    a0.acos()
}
fn f23(a0: f32) -> f32 {
    a0.atan()
}
fn f24(a0: f32) -> f32 {
    a0.sinh()
}
fn f25(a0: f32) -> f32 {
    a0.cosh()
}
fn f26(a0: f32) -> f32 {
    a0.tanh()
}
fn f27(a0: f32) -> f32 {
    a0.sin()
}
fn f28(a0: f32) -> f32 {
    a0.cos()
}
fn f29(a0: f32) -> f32 {
    a0.round()
}
fn f30(a0: f32) -> f32 {
    a0.log2()
}
fn f31(a0: f32, a1: f32) -> f32 {
    a0.powf(a1)
}
fn f32(a0: f32, a1: f32) -> f32 {
    a0 % a1
}
fn f33(a0: f32, a1: f32) -> f32 {
    a0.atan2(a1)
}
fn f34(a0: f32, a1: f32) -> f32 {
    a0.hypot(a1)
}
fn f35(a0: f32, a1: f32) -> f32 {
    a0.min(a1)
}
fn f36(a0: f32, a1: f32) -> f32 {
    a0.max(a1)
}
fn f37(a0: f32, a1: f32) -> f32 {
    a0.copysign(a1)
}
fn f38(a0: f32) -> i64 {
    a0.round() as i64
}
fn f39(a0: i32) -> f64 {
    (a0 as f64).sqrt()
}
fn f40(a0: f64, a1: i32) -> f64 {
    a0.powf(a1 as f64)
}
fn f41(a0: i32, a1: f64) -> f64 {
    (a0 as f64).powf(a1)
}
fn f42(a0: i32, a1: i32) -> f64 {
    (a0 as f64).powf(a1 as f64)
}
fn f43(a0: f32, a1: i32) -> f64 {
    (a0 as f64).powf(a1 as f64)
}
fn f44(a0: f32) -> bool {
    a0.is_nan()
}
fn f45(a0: f64) -> bool {
    a0.is_nan()
}
fn f46(a0: f32) -> bool {
    a0.is_infinite()
}
fn f47(a0: f64) -> bool {
    a0.is_infinite()
}
fn f48(a0: f32) -> bool {
    a0.is_finite()
}
fn f49(a0: f64) -> bool {
    a0.is_finite()
}
fn f50(a0: f32) -> bool {
    a0.is_sign_negative()
}
fn f51(a0: f64) -> bool {
    a0.is_sign_negative()
}

fn f52(a0: f64) -> f64 {
    a0.cos()
}

fn f53(a0: f64) -> f64 {
    a0.sin()
}

fn f54(a0: f64) -> f64 {
    a0.tan()
}

fn f55(a0: f64) -> f64 {
    a0.acos()
}

fn f56(a0: f64) -> f64 {
    a0.asin()
}

fn f57(a0: f64) -> f64 {
    a0.atan()
}

fn f58(a0: f64) -> f64 {
    a0.cosh()
}

fn f59(a0: f64) -> f64 {
    a0.sinh()
}

fn f60(a0: f64) -> f64 {
    a0.tanh()
}

fn f61(a0: f64) -> f64 {
    a0.exp()
}

fn f62(a0: f64) -> f64 {
    a0.exp2()
}

fn f63(a0: f64) -> f64 {
    a0.exp_m1()
}

fn f64(a0: f64) -> f64 {
    a0.ln()
}

fn f65(a0: f64) -> f64 {
    a0.log10()
}

fn f66(a0: f64) -> f64 {
    a0.log2()
}

fn f67(a0: f64) -> f64 {
    a0.ln_1p()
}

fn f68(a0: f64) -> f64 {
    a0.sqrt()
}

fn f69(a0: f64) -> f64 {
    a0.cbrt()
}

fn f70(a0: f64) -> f64 {
    a0.ceil()
}

fn f71(a0: f64) -> f64 {
    a0.floor()
}

fn f72(a0: f64) -> f64 {
    a0.trunc()
}

fn f73(a0: f64) -> f64 {
    a0.round()
}

fn f74(a0: f64) -> f64 {
    a0.abs()
}

fn f75(a0: f32) -> f32 {
    a0.round_ties_even()
}

fn f76(a0: f64) -> f64 {
    a0.round_ties_even()
}

fn f77(a0: f32) -> f32 {
    a0.round_ties_even()
}

fn f78(a0: f64) -> f64 {
    a0.round_ties_even()
}

fn f79(a0: f32) -> f32 {
    libcc2rs::math::acoshf(a0)
}

fn f80(a0: f64) -> f64 {
    libcc2rs::math::acosh(a0)
}

fn f81(a0: f32) -> f32 {
    libcc2rs::math::asinhf(a0)
}

fn f82(a0: f64) -> f64 {
    libcc2rs::math::asinh(a0)
}

fn f83(a0: f32) -> f32 {
    libcc2rs::math::atanhf(a0)
}

fn f84(a0: f64) -> f64 {
    libcc2rs::math::atanh(a0)
}

fn f85(a0: f32) -> f32 {
    libcc2rs::math::erff(a0)
}

fn f86(a0: f64) -> f64 {
    libcc2rs::math::erf(a0)
}

fn f87(a0: f32) -> f32 {
    libcc2rs::math::erfcf(a0)
}

fn f88(a0: f64) -> f64 {
    libcc2rs::math::erfc(a0)
}

fn f89(a0: f32) -> f32 {
    libcc2rs::math::lgammaf(a0)
}

fn f90(a0: f64) -> f64 {
    libcc2rs::math::lgamma(a0)
}

fn f91(a0: f32) -> f32 {
    libcc2rs::math::logbf(a0)
}

fn f92(a0: f64) -> f64 {
    libcc2rs::math::logb(a0)
}

fn f93(a0: f32) -> f32 {
    libcc2rs::math::tgammaf(a0)
}

fn f94(a0: f64) -> f64 {
    libcc2rs::math::tgamma(a0)
}

fn f95(a0: f64, a1: f64) -> f64 {
    a0.powf(a1)
}

fn f96(a0: f64, a1: f64) -> f64 {
    a0.hypot(a1)
}

fn f97(a0: f64, a1: f64) -> f64 {
    a0.atan2(a1)
}

fn f98(a0: f64, a1: f64) -> f64 {
    a0.max(a1)
}

fn f99(a0: f64, a1: f64) -> f64 {
    a0.min(a1)
}

fn f100(a0: f64, a1: f64) -> f64 {
    a0.copysign(a1)
}

fn f101(a0: f32, a1: f32) -> f32 {
    libcc2rs::math::fdimf(a0, a1)
}

fn f102(a0: f64, a1: f64) -> f64 {
    libcc2rs::math::fdim(a0, a1)
}

fn f103(a0: f32, a1: f32) -> f32 {
    libcc2rs::math::nextafterf(a0, a1)
}

fn f104(a0: f64, a1: f64) -> f64 {
    libcc2rs::math::nextafter(a0, a1)
}

fn f105(a0: f32, a1: f32) -> f32 {
    libcc2rs::math::remainderf(a0, a1)
}

fn f106(a0: f64, a1: f64) -> f64 {
    libcc2rs::math::remainder(a0, a1)
}

fn f107(a0: f32, a1: f64) -> f32 {
    libcc2rs::math::nextafterf(a0, a1 as f32)
}

fn f108(a0: f64, a1: f64) -> f64 {
    libcc2rs::math::nextafter(a0, a1)
}

fn f109(a0: f64, a1: f64) -> f64 {
    a0 % a1
}

fn f110(a0: f32, a1: f32, a2: f32) -> f32 {
    a0.mul_add(a1, a2)
}

fn f111(a0: f64, a1: f64, a2: f64) -> f64 {
    a0.mul_add(a1, a2)
}

fn f112(a0: f32) -> i32 {
    libcc2rs::math::ilogbf(a0)
}

fn f113(a0: f64) -> i32 {
    libcc2rs::math::ilogb(a0)
}

fn f114(a0: f32, a1: i32) -> f32 {
    libcc2rs::math::scalbnf(a0, a1)
}

fn f115(a0: f64, a1: i32) -> f64 {
    libcc2rs::math::scalbn(a0, a1)
}

fn f116(a0: f32, a1: i32) -> f32 {
    libcc2rs::math::scalbnf(a0, a1)
}

fn f117(a0: f64, a1: i32) -> f64 {
    libcc2rs::math::scalbn(a0, a1)
}

fn f118(a0: f32, a1: i64) -> f32 {
    libcc2rs::math::scalblnf(a0, a1)
}

fn f119(a0: f64, a1: i64) -> f64 {
    libcc2rs::math::scalbln(a0, a1)
}

fn f120(a0: f64) -> i64 {
    a0.round() as i64
}

fn f121(a0: f32) -> i64 {
    a0.round() as i64
}

fn f122(a0: f64) -> i64 {
    a0.round() as i64
}

fn f123(a0: f32) -> i64 {
    a0.round_ties_even() as i64
}

fn f124(a0: f64) -> i64 {
    a0.round_ties_even() as i64
}

fn f125(a0: f32) -> i64 {
    a0.round_ties_even() as i64
}

fn f126(a0: f64) -> i64 {
    a0.round_ties_even() as i64
}

unsafe fn f127(a0: f32, a1: *mut i32) -> f32 {
    let (__result, __out) = libcc2rs::math::frexpf(a0);
    *a1 = __out;
    __result
}

unsafe fn f128(a0: f64, a1: *mut i32) -> f64 {
    let (__result, __out) = libcc2rs::math::frexp(a0);
    *a1 = __out;
    __result
}

unsafe fn f129(a0: f32, a1: f32, a2: *mut i32) -> f32 {
    let (__result, __out) = libcc2rs::math::remquof(a0, a1);
    *a2 = __out;
    __result
}

unsafe fn f130(a0: f64, a1: f64, a2: *mut i32) -> f64 {
    let (__result, __out) = libcc2rs::math::remquo(a0, a1);
    *a2 = __out;
    __result
}

unsafe fn f131(a0: f32, a1: *mut f32) -> f32 {
    let __x = a0;
    let __out = __x.trunc();
    *a1 = __out;
    if __x.is_infinite() {
        0.0_f32.copysign(__x)
    } else {
        (__x - __out).copysign(__x)
    }
}

unsafe fn f132(a0: f64, a1: *mut f64) -> f64 {
    let __x = a0;
    let __out = __x.trunc();
    *a1 = __out;
    if __x.is_infinite() {
        0.0_f64.copysign(__x)
    } else {
        (__x - __out).copysign(__x)
    }
}

fn f133(a0: f64) -> f64 {
    a0.abs()
}

fn f134(a0: f32) -> i32 {
    libcc2rs::math::fpclassify(a0.classify())
}

fn f135(a0: f64) -> i32 {
    libcc2rs::math::fpclassify(a0.classify())
}

fn f136(a0: f64) -> i32 {
    libcc2rs::math::fpclassify(a0.classify())
}

fn f137(a0: f32) -> bool {
    a0.is_normal()
}

fn f138(a0: f64) -> bool {
    a0.is_normal()
}

fn f139(a0: f64) -> bool {
    a0.is_normal()
}

fn f140(a0: f64) -> bool {
    a0.is_nan()
}

fn f141(a0: f64) -> bool {
    a0.is_infinite()
}

fn f142(a0: f64) -> bool {
    a0.is_finite()
}

fn f143(a0: f64) -> bool {
    a0.is_sign_negative()
}

fn f144(a0: f32, a1: f32) -> bool {
    a0 > a1
}

fn f145(a0: f64, a1: f64) -> bool {
    a0 > a1
}

fn f146(a0: f64, a1: f64) -> bool {
    a0 > a1
}

fn f147(a0: f32, a1: f32) -> bool {
    a0 >= a1
}

fn f148(a0: f64, a1: f64) -> bool {
    a0 >= a1
}

fn f149(a0: f64, a1: f64) -> bool {
    a0 >= a1
}

fn f150(a0: f32, a1: f32) -> bool {
    a0 < a1
}

fn f151(a0: f64, a1: f64) -> bool {
    a0 < a1
}

fn f152(a0: f64, a1: f64) -> bool {
    a0 < a1
}

fn f153(a0: f32, a1: f32) -> bool {
    a0 <= a1
}

fn f154(a0: f64, a1: f64) -> bool {
    a0 <= a1
}

fn f155(a0: f64, a1: f64) -> bool {
    a0 <= a1
}

fn f156(a0: f32, a1: f32) -> bool {
    a0 < a1 || a0 > a1
}

fn f157(a0: f64, a1: f64) -> bool {
    a0 < a1 || a0 > a1
}

fn f158(a0: f64, a1: f64) -> bool {
    a0 < a1 || a0 > a1
}

fn f159(a0: f32, a1: f32) -> bool {
    a0.is_nan() || a1.is_nan()
}

fn f160(a0: f64, a1: f64) -> bool {
    a0.is_nan() || a1.is_nan()
}

fn f161(a0: f64, a1: f64) -> bool {
    a0.is_nan() || a1.is_nan()
}
