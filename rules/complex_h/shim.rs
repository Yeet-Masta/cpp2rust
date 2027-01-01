// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions of <complex.h>, which take the complex numbers as C does.

use crate::Complex;

unsafe extern "C" {
    #[link_name = "cabs"]
    pub safe fn c_cabs(z: Complex<f64>) -> f64;
    #[link_name = "cabsf"]
    pub safe fn c_cabsf(z: Complex<f32>) -> f32;
    #[link_name = "carg"]
    pub safe fn c_carg(z: Complex<f64>) -> f64;
    #[link_name = "cargf"]
    pub safe fn c_cargf(z: Complex<f32>) -> f32;
    #[link_name = "cacos"]
    pub safe fn c_cacos(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "cacosf"]
    pub safe fn c_cacosf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "casin"]
    pub safe fn c_casin(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "casinf"]
    pub safe fn c_casinf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "catan"]
    pub safe fn c_catan(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "catanf"]
    pub safe fn c_catanf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "ccos"]
    pub safe fn c_ccos(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "ccosf"]
    pub safe fn c_ccosf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "csin"]
    pub safe fn c_csin(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "csinf"]
    pub safe fn c_csinf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "ctan"]
    pub safe fn c_ctan(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "ctanf"]
    pub safe fn c_ctanf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "cacosh"]
    pub safe fn c_cacosh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "cacoshf"]
    pub safe fn c_cacoshf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "casinh"]
    pub safe fn c_casinh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "casinhf"]
    pub safe fn c_casinhf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "catanh"]
    pub safe fn c_catanh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "catanhf"]
    pub safe fn c_catanhf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "ccosh"]
    pub safe fn c_ccosh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "ccoshf"]
    pub safe fn c_ccoshf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "csinh"]
    pub safe fn c_csinh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "csinhf"]
    pub safe fn c_csinhf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "ctanh"]
    pub safe fn c_ctanh(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "ctanhf"]
    pub safe fn c_ctanhf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "cexp"]
    pub safe fn c_cexp(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "cexpf"]
    pub safe fn c_cexpf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "clog"]
    pub safe fn c_clog(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "clogf"]
    pub safe fn c_clogf(z: Complex<f32>) -> Complex<f32>;
    #[cfg(target_os = "linux")]
    #[link_name = "clog10"]
    pub safe fn c_clog10(z: Complex<f64>) -> Complex<f64>;
    #[cfg(target_os = "linux")]
    #[link_name = "clog10f"]
    pub safe fn c_clog10f(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "csqrt"]
    pub safe fn c_csqrt(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "csqrtf"]
    pub safe fn c_csqrtf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "conj"]
    pub safe fn c_conj(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "conjf"]
    pub safe fn c_conjf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "cproj"]
    pub safe fn c_cproj(z: Complex<f64>) -> Complex<f64>;
    #[link_name = "cprojf"]
    pub safe fn c_cprojf(z: Complex<f32>) -> Complex<f32>;
    #[link_name = "cpow"]
    pub safe fn c_cpow(z: Complex<f64>, w: Complex<f64>) -> Complex<f64>;
    #[link_name = "cpowf"]
    pub safe fn c_cpowf(z: Complex<f32>, w: Complex<f32>) -> Complex<f32>;
}
