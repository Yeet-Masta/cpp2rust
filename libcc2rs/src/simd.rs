// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! The vectors of `std::arch`, which the functions of `<immintrin.h>` and the
//! headers that it includes are called with.

use std::arch::x86_64::*;

use crate::{Align16, Align32, Align64, Vector};

macro_rules! impl_conversions {
    ($($vector:ty = $simd:ty),* $(,)?) => { $(
        impl From<$vector> for $simd {
            #[inline]
            fn from(value: $vector) -> Self {
                // SAFETY: both have the same size, and every value is valid.
                unsafe { std::mem::transmute(value) }
            }
        }

        impl From<$simd> for $vector {
            #[inline]
            fn from(value: $simd) -> Self {
                // SAFETY: both have the same size, and every value is valid.
                unsafe { std::mem::transmute(value) }
            }
        }
    )* };
}

impl_conversions!(
    Vector<[f32; 4], Align16> = __m128,
    Vector<[f64; 2], Align16> = __m128d,
    Vector<[i64; 2], Align16> = __m128i,
    Vector<[f32; 8], Align32> = __m256,
    Vector<[f64; 4], Align32> = __m256d,
    Vector<[i64; 4], Align32> = __m256i,
    Vector<[f32; 16], Align64> = __m512,
    Vector<[f64; 8], Align64> = __m512d,
    Vector<[i64; 8], Align64> = __m512i,
);

/// Calls a function of `std::arch`. It may need a feature of the processor,
/// which the program is compiled for in C.
#[macro_export]
macro_rules! simd {
    ($name:ident($($arg:expr),* $(,)?)) => {{
        #[allow(deprecated, unused_unsafe)]
        // SAFETY: the function has no other requirement than the feature.
        unsafe { ::std::arch::x86_64::$name($($arg),*) }
    }};
}

/// The instructions of inline assembly, which the translator has checked: they
/// access no other memory than the copies of their operands, and declare the
/// registers that they change.
#[cfg(target_arch = "x86_64")]
#[macro_export]
macro_rules! safe_asm {
    ($($arg:tt)*) => {
        // SAFETY: see above.
        unsafe { ::core::arch::asm!($($arg)*) }
    };
}
