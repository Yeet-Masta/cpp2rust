// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use libcc2rs::*;

fn f160(a0: f64, a1: Ptr<i32>) -> f64 {
    let (__result, __out) = libcc2rs::math::frexp(a0);
    a1.write(__out);
    __result
}

fn f161(a0: f32, a1: Ptr<i32>) -> f32 {
    let (__result, __out) = libcc2rs::math::frexpf(a0);
    a1.write(__out);
    __result
}

fn f162(a0: f64, a1: Ptr<i32>) -> f64 {
    let (__result, __out) = libcc2rs::math::frexp(a0);
    a1.write(__out);
    __result
}

fn f163(a0: f64, a1: f64, a2: Ptr<i32>) -> f64 {
    let (__result, __out) = libcc2rs::math::remquo(a0, a1);
    a2.write(__out);
    __result
}

fn f164(a0: f32, a1: f32, a2: Ptr<i32>) -> f32 {
    let (__result, __out) = libcc2rs::math::remquof(a0, a1);
    a2.write(__out);
    __result
}

fn f165(a0: f64, a1: f64, a2: Ptr<i32>) -> f64 {
    let (__result, __out) = libcc2rs::math::remquo(a0, a1);
    a2.write(__out);
    __result
}

fn f166(a0: f64, a1: Ptr<f64>) -> f64 {
    let __x = a0;
    let __out = __x.trunc();
    a1.write(__out);
    if __x.is_infinite() {
        0.0_f64.copysign(__x)
    } else {
        (__x - __out).copysign(__x)
    }
}

fn f167(a0: f32, a1: Ptr<f32>) -> f32 {
    let __x = a0;
    let __out = __x.trunc();
    a1.write(__out);
    if __x.is_infinite() {
        0.0_f32.copysign(__x)
    } else {
        (__x - __out).copysign(__x)
    }
}

fn f168(a0: f64, a1: Ptr<f64>) -> f64 {
    let __x = a0;
    let __out = __x.trunc();
    a1.write(__out);
    if __x.is_infinite() {
        0.0_f64.copysign(__x)
    } else {
        (__x - __out).copysign(__x)
    }
}

fn f169(a0: Ptr<i8>) -> f64 {
    f64::NAN
}

fn f170(a0: Ptr<i8>) -> f32 {
    f32::NAN
}

fn f171(a0: Ptr<i8>) -> f64 {
    f64::NAN
}
