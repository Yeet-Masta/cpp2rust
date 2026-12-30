// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of the math library of C that Rust doesn't have, or that it
// computes in another way. None has preconditions.

use std::ffi::c_int;

macro_rules! math {
    ($($name:ident / $name_f:ident ($($arg:ident: $ty:ident),*) -> $ret:ident;)*) => {
        #[allow(non_camel_case_types)]
        mod c {
            use super::*;
            type double = f64;
            #[link(name = "m")]
            unsafe extern "C" {
                $(pub safe fn $name($($arg: $ty),*) -> $ret;)*
            }
            pub mod float {
                use super::*;
                type double = f32;
                #[link(name = "m")]
                unsafe extern "C" {
                    $(pub safe fn $name_f($($arg: $ty),*) -> $ret;)*
                }
            }
        }
        $(
            pub use c::$name;
            pub use c::float::$name_f;
        )*
    };
}

math! {
    acosh / acoshf (x: double) -> double;
    asinh / asinhf (x: double) -> double;
    atanh / atanhf (x: double) -> double;
    erf / erff (x: double) -> double;
    erfc / erfcf (x: double) -> double;
    fdim / fdimf (x: double, y: double) -> double;
    ilogb / ilogbf (x: double) -> c_int;
    lgamma / lgammaf (x: double) -> double;
    logb / logbf (x: double) -> double;
    nextafter / nextafterf (x: double, y: double) -> double;
    remainder / remainderf (x: double, y: double) -> double;
    scalbln / scalblnf (x: double, n: i64) -> double;
    scalbn / scalbnf (x: double, n: c_int) -> double;
    tgamma / tgammaf (x: double) -> double;
}

unsafe extern "C" {
    #[link_name = "frexp"]
    fn c_frexp(x: f64, exponent: *mut c_int) -> f64;
    #[link_name = "frexpf"]
    fn c_frexpf(x: f32, exponent: *mut c_int) -> f32;
    #[link_name = "remquo"]
    fn c_remquo(x: f64, y: f64, quotient: *mut c_int) -> f64;
    #[link_name = "remquof"]
    fn c_remquof(x: f32, y: f32, quotient: *mut c_int) -> f32;
}

pub fn frexp(x: f64) -> (f64, i32) {
    let mut exponent = 0;
    let fraction = unsafe { c_frexp(x, &mut exponent) };
    (fraction, exponent)
}

pub fn frexpf(x: f32) -> (f32, i32) {
    let mut exponent = 0;
    let fraction = unsafe { c_frexpf(x, &mut exponent) };
    (fraction, exponent)
}

pub fn remquo(x: f64, y: f64) -> (f64, i32) {
    let mut quotient = 0;
    let remainder = unsafe { c_remquo(x, y, &mut quotient) };
    (remainder, quotient)
}

pub fn remquof(x: f32, y: f32) -> (f32, i32) {
    let mut quotient = 0;
    let remainder = unsafe { c_remquof(x, y, &mut quotient) };
    (remainder, quotient)
}

// Like isinf, but negative for negative infinity.
pub fn isinf_sign(x: f64) -> i32 {
    if x.is_infinite() {
        x.signum() as i32
    } else {
        0
    }
}

// The value of an FP_* macro of C.
pub fn fpclassify(category: std::num::FpCategory) -> i32 {
    match category {
        std::num::FpCategory::Nan => 0,
        std::num::FpCategory::Infinite => 1,
        std::num::FpCategory::Zero => 2,
        std::num::FpCategory::Subnormal => 3,
        std::num::FpCategory::Normal => 4,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_by_pointer() {
        assert_eq!(frexp(10.0), (0.625, 4));
        assert_eq!(frexpf(-0.5), (-0.5, 0));
        assert_eq!(remquo(7.0, 2.0), (-1.0, 4));
        assert_eq!(scalbn(0.75, 3), 6.0);
        assert_eq!(ilogbf(8.5), 3);
    }
}
