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
fn f4(a0: f64) -> f64 {
    a0.log2()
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
