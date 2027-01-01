// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f1(a0: Complex<f64>) -> f64 {
    libcc2rs::c_cabs(a0)
}

fn f2(a0: Complex<f32>) -> f32 {
    libcc2rs::c_cabsf(a0)
}

fn f3(a0: Complex<f64>) -> f64 {
    libcc2rs::c_cabs(a0)
}

fn f4(a0: Complex<f64>) -> f64 {
    libcc2rs::c_carg(a0)
}

fn f5(a0: Complex<f32>) -> f32 {
    libcc2rs::c_cargf(a0)
}

fn f6(a0: Complex<f64>) -> f64 {
    libcc2rs::c_carg(a0)
}

fn f7(a0: Complex<f64>) -> f64 {
    a0.re
}

fn f8(a0: Complex<f32>) -> f32 {
    a0.re
}

fn f9(a0: Complex<f64>) -> f64 {
    a0.re
}

fn f10(a0: Complex<f64>) -> f64 {
    a0.im
}

fn f11(a0: Complex<f32>) -> f32 {
    a0.im
}

fn f12(a0: Complex<f64>) -> f64 {
    a0.im
}

fn f13(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cacos(a0)
}

fn f14(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_cacosf(a0)
}

fn f15(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cacos(a0)
}

fn f16(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_casin(a0)
}

fn f17(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_casinf(a0)
}

fn f18(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_casin(a0)
}

fn f19(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_catan(a0)
}

fn f20(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_catanf(a0)
}

fn f21(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_catan(a0)
}

fn f22(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ccos(a0)
}

fn f23(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_ccosf(a0)
}

fn f24(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ccos(a0)
}

fn f25(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csin(a0)
}

fn f26(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_csinf(a0)
}

fn f27(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csin(a0)
}

fn f28(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ctan(a0)
}

fn f29(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_ctanf(a0)
}

fn f30(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ctan(a0)
}

fn f31(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cacosh(a0)
}

fn f32(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_cacoshf(a0)
}

fn f33(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cacosh(a0)
}

fn f34(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_casinh(a0)
}

fn f35(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_casinhf(a0)
}

fn f36(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_casinh(a0)
}

fn f37(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_catanh(a0)
}

fn f38(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_catanhf(a0)
}

fn f39(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_catanh(a0)
}

fn f40(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ccosh(a0)
}

fn f41(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_ccoshf(a0)
}

fn f42(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ccosh(a0)
}

fn f43(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csinh(a0)
}

fn f44(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_csinhf(a0)
}

fn f45(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csinh(a0)
}

fn f46(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ctanh(a0)
}

fn f47(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_ctanhf(a0)
}

fn f48(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_ctanh(a0)
}

fn f49(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cexp(a0)
}

fn f50(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_cexpf(a0)
}

fn f51(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cexp(a0)
}

fn f52(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_clog(a0)
}

fn f53(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_clogf(a0)
}

fn f54(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_clog(a0)
}

fn f55(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csqrt(a0)
}

fn f56(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_csqrtf(a0)
}

fn f57(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_csqrt(a0)
}

fn f58(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_conj(a0)
}

fn f59(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_conjf(a0)
}

fn f60(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_conj(a0)
}

fn f61(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cproj(a0)
}

fn f62(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_cprojf(a0)
}

fn f63(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cproj(a0)
}

fn f64(a0: Complex<f64>, a1: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cpow(a0, a1)
}

fn f65(a0: Complex<f32>, a1: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_cpowf(a0, a1)
}

fn f66(a0: Complex<f64>, a1: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_cpow(a0, a1)
}

#[cfg(target_os = "linux")]
fn f67(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_clog10(a0)
}

#[cfg(target_os = "linux")]
fn f68(a0: Complex<f32>) -> Complex<f32> {
    libcc2rs::c_clog10f(a0)
}

#[cfg(target_os = "linux")]
fn f69(a0: Complex<f64>) -> Complex<f64> {
    libcc2rs::c_clog10(a0)
}
