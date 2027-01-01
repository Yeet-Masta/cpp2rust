// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The complex numbers of C.

use std::any::{Any, TypeId};
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Not, Sub, SubAssign};

use crate::fn_ptr_arg::{ArgRepr, record_from_repr};
use crate::reinterpret::ByteRepr;

/// `_Complex T`, which has the layout of an array of the two parts.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex<T> {
    pub re: T,
    pub im: T,
}

impl<T> Complex<T> {
    pub const fn new(re: T, im: T) -> Self {
        Complex { re, im }
    }
}

/// The conversions between numbers, of which at least one is complex.
pub trait CastFrom<T> {
    fn cast_from(value: T) -> Self;
}

macro_rules! impl_from_real {
    ($part:ty: $($real:ty),*) => { $(
        impl CastFrom<$real> for Complex<$part> {
            fn cast_from(value: $real) -> Self {
                Complex::new(value as $part, 0 as $part)
            }
        }
        impl CastFrom<Complex<$part>> for $real {
            fn cast_from(value: Complex<$part>) -> Self {
                value.re as $real
            }
        }
    )* };
}

pub struct ComplexFields {
    pub re: RealPart,
    pub im: ImaginaryPart,
}

#[derive(Clone, Copy)]
pub struct RealPart;

#[derive(Clone, Copy)]
pub struct ImaginaryPart;

macro_rules! impl_complex {
    ($($part:ident),*) => { $(
        impl_from_real!($part: i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

        impl CastFrom<bool> for Complex<$part> {
            fn cast_from(value: bool) -> Self {
                Complex::new(value as u8 as $part, 0 as $part)
            }
        }

        impl CastFrom<Complex<$part>> for bool {
            fn cast_from(value: Complex<$part>) -> Self {
                value != Complex::default()
            }
        }

        impl_complex!(@parts $part: f32, f64, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

        impl PartialEq<$part> for Complex<$part> {
            fn eq(&self, other: &$part) -> bool {
                self.re == *other && self.im == 0 as $part
            }
        }

        impl PartialEq<Complex<$part>> for $part {
            fn eq(&self, other: &Complex<$part>) -> bool {
                other == self
            }
        }

        impl Neg for Complex<$part> {
            type Output = Self;
            fn neg(self) -> Self {
                Complex::new(<$part as Part>::neg(self.re), <$part as Part>::neg(self.im))
            }
        }

        // The conjugate, an extension of GNU C.
        impl Not for Complex<$part> {
            type Output = Self;
            fn not(self) -> Self {
                Complex::new(self.re, <$part as Part>::neg(self.im))
            }
        }

        impl_complex!(@operator $part Add add AddAssign add_assign);
        impl_complex!(@operator $part Sub sub SubAssign sub_assign);
        impl_complex!(@operator $part Mul mul MulAssign mul_assign);
        impl_complex!(@operator $part Div div DivAssign div_assign);

        impl ByteRepr for Complex<$part> {

            fn locate(&self, offset: usize, ty: TypeId) -> Option<&dyn Any> {
                let part = match offset {
                    0 if ty == TypeId::of::<Self>() => return Some(self),
                    0 => &self.re,
                    _ if offset == size_of::<$part>() => &self.im,
                    _ => return None,
                };
                (ty == TypeId::of::<$part>()).then_some(part)
            }

            fn locate_mut(&mut self, offset: usize, ty: TypeId) -> Option<&mut dyn Any> {
                let part = match offset {
                    0 if ty == TypeId::of::<Self>() => return Some(self),
                    0 => &mut self.re,
                    _ if offset == size_of::<$part>() => &mut self.im,
                    _ => return None,
                };
                (ty == TypeId::of::<$part>()).then_some(part)
            }

            fn len_at(&self, _offset: usize) -> Option<usize> {
                None
            }

            fn byte_size() -> usize {
                size_of::<Self>()
            }
            fn to_bytes(&self, buf: &mut [u8]) {
                let (re, im) = buf.split_at_mut(size_of::<$part>());
                self.re.to_bytes(re);
                self.im.to_bytes(im);
            }
            fn from_bytes(buf: &[u8]) -> Self {
                let (re, im) = buf.split_at(size_of::<$part>());
                Complex::new(<$part>::from_bytes(re), <$part>::from_bytes(im))
            }
            fn cloned(values: &[Self]) -> Option<Vec<Self>> {
                Some(values.to_vec())
            }
        }

        impl crate::fn_ptr_arg::FnPtrArg for Complex<$part> {
            fn to_repr(self) -> ArgRepr {
                ArgRepr::Record(Box::new(self))
            }
            fn from_repr(repr: ArgRepr) -> Self {
                record_from_repr(repr)
            }
        }

        impl crate::Field<Complex<$part>> for RealPart {
            type Type = $part;
            const OFFSET: usize = 0;
            fn get(s: &Complex<$part>) -> &$part {
                &s.re
            }
            fn get_mut(s: &mut Complex<$part>) -> &mut $part {
                &mut s.re
            }
        }

        impl crate::Field<Complex<$part>> for ImaginaryPart {
            type Type = $part;
            const OFFSET: usize = size_of::<$part>();
            fn get(s: &Complex<$part>) -> &$part {
                &s.im
            }
            fn get_mut(s: &mut Complex<$part>) -> &mut $part {
                &mut s.im
            }
        }

        impl crate::Record for Complex<$part> {
            type Fields = ComplexFields;
            const FIELDS: ComplexFields = ComplexFields { re: RealPart, im: ImaginaryPart };
        }

    )* };

    (@parts $to:ty: $($from:ty),*) => { $(
        impl CastFrom<Complex<$from>> for Complex<$to> {
            fn cast_from(value: Complex<$from>) -> Self {
                Complex::new(value.re as $to, value.im as $to)
            }
        }
    )* };

    // One of the operands may be real, and isn't converted then, which matters
    // for infinities and signed zeros.
    (@operator $part:ident $trait:ident $name:ident $assign_trait:ident $assign:ident) => {
        impl $trait for Complex<$part> {
            type Output = Self;
            fn $name(self, other: Self) -> Self {
                <$part as Part>::$name(self, other)
            }
        }
        impl $trait<$part> for Complex<$part> {
            type Output = Self;
            fn $name(self, other: $part) -> Self {
                complex_and_real::$name(self, other)
            }
        }
        impl $trait<Complex<$part>> for $part {
            type Output = Complex<$part>;
            fn $name(self, other: Complex<$part>) -> Complex<$part> {
                real_and_complex::$name(self, other)
            }
        }
        impl $assign_trait for Complex<$part> {
            fn $assign(&mut self, other: Self) {
                *self = $trait::$name(*self, other);
            }
        }
        impl $assign_trait<$part> for Complex<$part> {
            fn $assign(&mut self, other: $part) {
                *self = $trait::$name(*self, other);
            }
        }
    };
}

trait Part: Copy + Default {
    fn plus(self, other: Self) -> Self;
    fn minus(self, other: Self) -> Self;
    fn times(self, other: Self) -> Self;
    fn over(self, other: Self) -> Self;
    fn neg(self) -> Self;

    fn add(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
        Complex::new(a.re.plus(b.re), a.im.plus(b.im))
    }

    fn sub(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
        Complex::new(a.re.minus(b.re), a.im.minus(b.im))
    }

    fn mul(a: Complex<Self>, b: Complex<Self>) -> Complex<Self>;
    fn div(a: Complex<Self>, b: Complex<Self>) -> Complex<Self>;
}

mod complex_and_real {
    use super::{Complex, Part};

    pub fn add<T: Part>(a: Complex<T>, b: T) -> Complex<T> {
        Complex::new(a.re.plus(b), a.im)
    }

    pub fn sub<T: Part>(a: Complex<T>, b: T) -> Complex<T> {
        Complex::new(a.re.minus(b), a.im)
    }

    pub fn mul<T: Part>(a: Complex<T>, b: T) -> Complex<T> {
        Complex::new(a.re.times(b), a.im.times(b))
    }

    pub fn div<T: Part>(a: Complex<T>, b: T) -> Complex<T> {
        Complex::new(a.re.over(b), a.im.over(b))
    }
}

mod real_and_complex {
    use super::{Complex, Part};

    pub fn add<T: Part>(a: T, b: Complex<T>) -> Complex<T> {
        Complex::new(a.plus(b.re), b.im)
    }

    pub fn sub<T: Part>(a: T, b: Complex<T>) -> Complex<T> {
        Complex::new(a.minus(b.re), b.im.neg())
    }

    pub fn mul<T: Part>(a: T, b: Complex<T>) -> Complex<T> {
        Complex::new(a.times(b.re), a.times(b.im))
    }

    pub fn div<T: Part>(a: T, b: Complex<T>) -> Complex<T> {
        T::div(Complex::new(a, T::default()), b)
    }
}

// The multiplication and the division are those of the compiler's runtime, which
// treat infinities as annex G of the C standard says.
macro_rules! impl_float_part {
    ($part:ident, $mul:ident, $div:ident) => {
        unsafe extern "C" {
            safe fn $mul(a: $part, b: $part, c: $part, d: $part) -> Complex<$part>;
            safe fn $div(a: $part, b: $part, c: $part, d: $part) -> Complex<$part>;
        }

        impl Part for $part {
            fn plus(self, other: Self) -> Self {
                self + other
            }
            fn minus(self, other: Self) -> Self {
                self - other
            }
            fn times(self, other: Self) -> Self {
                self * other
            }
            fn over(self, other: Self) -> Self {
                self / other
            }
            fn neg(self) -> Self {
                -self
            }

            fn mul(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
                $mul(a.re, a.im, b.re, b.im)
            }

            fn div(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
                $div(a.re, a.im, b.re, b.im)
            }
        }
    };
}

// The integers are an extension of GNU C.
macro_rules! impl_integer_part {
    ($($part:ident),*) => { $(
        impl Part for $part {
            fn plus(self, other: Self) -> Self {
                self.wrapping_add(other)
            }
            fn minus(self, other: Self) -> Self {
                self.wrapping_sub(other)
            }
            fn times(self, other: Self) -> Self {
                self.wrapping_mul(other)
            }
            fn over(self, other: Self) -> Self {
                self.wrapping_div(other)
            }
            fn neg(self) -> Self {
                self.wrapping_neg()
            }

            fn mul(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
                Complex::new(
                    a.re.times(b.re).minus(a.im.times(b.im)),
                    a.re.times(b.im).plus(a.im.times(b.re)),
                )
            }

            fn div(a: Complex<Self>, b: Complex<Self>) -> Complex<Self> {
                let square = b.re.times(b.re).plus(b.im.times(b.im));
                Complex::new(
                    a.re.times(b.re).plus(a.im.times(b.im)).over(square),
                    a.im.times(b.re).minus(a.re.times(b.im)).over(square),
                )
            }
        }
    )* };
}

impl_float_part!(f64, __muldc3, __divdc3);
impl_float_part!(f32, __mulsc3, __divsc3);
impl_complex!(f32, f64);
impl_integer_part!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);
impl_complex!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
);
