// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

//! The builtins that compute the exact result of an operation on integers of
//! any types, and say whether the type of the result can represent it.

use crate::{ByteRepr, Ptr};

/// The value of an integer of any type.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct AnyInt {
    negative: bool,
    magnitude: u128,
}

impl AnyInt {
    fn new(negative: bool, magnitude: u128) -> Self {
        Self {
            negative: negative && magnitude != 0,
            magnitude,
        }
    }

    // The low bits of the value in two's complement.
    fn bits(self) -> u128 {
        if self.negative {
            self.magnitude.wrapping_neg()
        } else {
            self.magnitude
        }
    }
}

pub trait Integer: Copy {
    fn to_any(self) -> AnyInt;
    /// The value modulo 2^N, where N is the width of the type.
    fn wrap(value: AnyInt) -> Self;
}

macro_rules! integer {
    ($($signed:ty)*; $($unsigned:ty)*) => {
        $(impl Integer for $signed {
            #[inline]
            fn to_any(self) -> AnyInt {
                AnyInt::new(self < 0, u128::from(self.unsigned_abs()))
            }
            #[inline]
            fn wrap(value: AnyInt) -> Self {
                value.bits() as Self
            }
        })*
        $(impl Integer for $unsigned {
            #[inline]
            fn to_any(self) -> AnyInt {
                AnyInt::new(false, self as u128)
            }
            #[inline]
            fn wrap(value: AnyInt) -> Self {
                value.bits() as Self
            }
        })*
    };
}

integer!(i8 i16 i32 i64 i128; u8 u16 u32 u64 u128 usize);

impl Integer for isize {
    #[inline]
    fn to_any(self) -> AnyInt {
        AnyInt::new(self < 0, self.unsigned_abs() as u128)
    }
    #[inline]
    fn wrap(value: AnyInt) -> Self {
        value.bits() as Self
    }
}

impl Integer for bool {
    #[inline]
    fn to_any(self) -> AnyInt {
        AnyInt::new(false, u128::from(self))
    }
    #[inline]
    fn wrap(value: AnyInt) -> Self {
        value.magnitude & 1 != 0
    }
}

fn add(a: AnyInt, b: AnyInt) -> (AnyInt, bool) {
    if a.negative == b.negative {
        let (magnitude, overflow) = a.magnitude.overflowing_add(b.magnitude);
        // The sum of the lowest numbers of 128 bits is 2^128.
        (
            AnyInt {
                negative: a.negative,
                magnitude,
            },
            overflow,
        )
    } else if a.magnitude >= b.magnitude {
        (AnyInt::new(a.negative, a.magnitude - b.magnitude), false)
    } else {
        (AnyInt::new(b.negative, b.magnitude - a.magnitude), false)
    }
}

fn narrow<R: Integer>((value, overflow): (AnyInt, bool)) -> (R, bool) {
    let result = R::wrap(value);
    (result, overflow || result.to_any() != value)
}

fn sum<R: Integer>(a: impl Integer, b: impl Integer) -> (R, bool) {
    narrow(add(a.to_any(), b.to_any()))
}

fn difference<R: Integer>(a: impl Integer, b: impl Integer) -> (R, bool) {
    let b = b.to_any();
    narrow(add(a.to_any(), AnyInt::new(!b.negative, b.magnitude)))
}

fn product<R: Integer>(a: impl Integer, b: impl Integer) -> (R, bool) {
    let (a, b) = (a.to_any(), b.to_any());
    let (magnitude, overflow) = a.magnitude.overflowing_mul(b.magnitude);
    narrow((
        AnyInt {
            negative: a.negative != b.negative && magnitude != 0,
            magnitude,
        },
        overflow,
    ))
}

macro_rules! builtins {
    ($($name:ident, $name_unsafe:ident, $compute:ident;)*) => {
        $(pub fn $name<R: Integer + ByteRepr>(
            a: impl Integer,
            b: impl Integer,
            result: Ptr<R>,
        ) -> bool {
            let (value, overflow) = $compute(a, b);
            result.write(value);
            overflow
        }

        /// # Safety
        /// `result` points to an integer.
        pub unsafe fn $name_unsafe<R: Integer>(
            a: impl Integer,
            b: impl Integer,
            result: *mut R,
        ) -> bool {
            let (value, overflow) = $compute(a, b);
            unsafe { result.write(value) };
            overflow
        })*
    };
}

builtins! {
    add_overflow, add_overflow_unsafe, sum;
    sub_overflow, sub_overflow_unsafe, difference;
    mul_overflow, mul_overflow_unsafe, product;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_types() {
        assert_eq!(sum::<u8>(200u8, 55i32), (255, false));
        assert_eq!(sum::<u8>(200u8, 56i32), (0, true));
        assert_eq!(sum::<u64>(u64::MAX, -1i32), (u64::MAX - 1, false));
        assert_eq!(difference::<u32>(1u32, 2u32), (u32::MAX, true));
        assert_eq!(difference::<i32>(1u32, 2u32), (-1, false));
        assert_eq!(product::<i64>(i64::MIN, -1i64), (i64::MIN, true));
        assert_eq!(product::<u64>(u64::MAX, u64::MAX), (1, true));
        assert_eq!(product::<i32>(-2i8, 3u64), (-6, false));
    }

    #[test]
    fn wide_types() {
        assert_eq!(sum::<i128>(i128::MIN, i128::MIN), (0, true));
        assert_eq!(difference::<i128>(0i128, i128::MIN), (i128::MIN, true));
        assert_eq!(product::<u128>(u128::MAX, 2u8), (u128::MAX - 1, true));
        assert_eq!(product::<i128>(i128::MIN, 1u8), (i128::MIN, false));
    }
}
